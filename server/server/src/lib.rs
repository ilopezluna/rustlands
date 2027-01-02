//! Transport: HTTP hello, and the match WebSocket API. All game rules live in
//! `rustlands-core`; this crate only manages connections, matches, and turn timers.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use futures_util::{SinkExt, StreamExt};
use rustlands_core::{
    battle,
    game::{EncounterKind, Event, Intent, Match, Pos, SkillKind},
    Envelope, Payload,
};
use tokio::sync::mpsc;

type Registry = Arc<Mutex<HashMap<String, LiveMatch>>>;

/// What the battle was fought over, so the server can apply the aftermath.
enum Encounter {
    Neutral {
        pos: Pos,
    },
    EnemyHero {
        player: u8,
        pos: Pos,
    },
    /// M15-T1: a town under siege — the defender is its garrison.
    Town {
        pos: Pos,
    },
    /// M20-T3: an unbreached guard post — its army fights, a win opens the pass.
    GuardPost {
        pos: Pos,
    },
    /// M25-T2: a neutral dwelling — its guards fight, a win flags it.
    Dwelling {
        pos: Pos,
    },
}

struct BattleState {
    battle: battle::Battle,
    attacker_hero: String,
    attacker_player: u8,
    defender_player: Option<u8>, // None → the server plays the neutral side
    encounter: Encounter,
    /// When the battle began: the adventure turn timer pauses for its duration.
    paused_at: Instant,
}

struct LiveMatch {
    id: String,
    game: Match,
    turn_seconds: u16,
    deadline: Instant,
    // shortcut: matches are never pruned; persistence/pruning lands in M3+
    conns: HashMap<u8, mpsc::UnboundedSender<Message>>,
    battle: Option<BattleState>,
    /// M4: player 2 is a bot and never joins by socket (issue #25).
    bot: bool,
}

const BOT_SEAT: u8 = 2;
pub fn build_router() -> Router {
    build_router_opts(true)
}

/// Test hook (issue #30): the same API with the background sweeper disabled,
/// so the handler path can be pinned without racing the task scheduler.
pub fn build_router_opts(sweep: bool) -> Router {
    let registry: Registry = Arc::default();
    if sweep {
        tokio::spawn(sweeper(registry.clone()));
    }
    Router::new()
        .route("/", get(hello))
        .route("/ws", get(ws_upgrade))
        .with_state(registry)
}

async fn hello() -> impl IntoResponse {
    concat!("rustlands server ", env!("CARGO_PKG_VERSION"), "\n")
}

async fn ws_upgrade(upgrade: WebSocketUpgrade, State(registry): State<Registry>) -> Response {
    upgrade.on_upgrade(move |socket| handle_conn(socket, registry))
}

/// Forces turn ends once their deadlines pass (configurable per-turn timer, issue #6).
async fn sweeper(registry: Registry) {
    loop {
        tokio::time::sleep(Duration::from_millis(250)).await;
        let mut matches = registry.lock().unwrap();
        let due: Vec<String> = matches
            .iter()
            .filter(|(_, lm)| {
                // A running battle pauses the adventure turn timer entirely.
                lm.game.winner.is_none() && lm.battle.is_none() && Instant::now() >= lm.deadline
            })
            .map(|(id, _)| id.clone())
            .collect();
        for id in due {
            let lm = matches.get_mut(&id).unwrap();
            if let Ok(events) = lm.game.apply(Intent::EndTurn) {
                lm.deadline = Instant::now() + Duration::from_secs(lm.turn_seconds.max(1) as u64);
                broadcast(lm, events);
                run_bot_turn(lm);
            }
        }
    }
}

fn envelope(payload: Payload) -> Envelope {
    Envelope {
        protocol: 1,
        payload,
    }
}

fn error(reason: &str) -> Envelope {
    envelope(Payload::Error {
        reason: reason.to_string(),
    })
}

fn send(tx: &mpsc::UnboundedSender<Message>, env: Envelope) {
    let _ = tx.send(Message::text(serde_json::to_string(&env).unwrap()));
}

/// Pushes a personalized snapshot (with the running battle, if any) to every player.
fn broadcast(lm: &mut LiveMatch, events: Vec<Event>) {
    let id = lm.id.clone();
    for (player, tx) in &lm.conns {
        let view = lm.game.view_for(&id, lm.turn_seconds, *player);
        let bv = lm.battle.as_ref().map(|bs| {
            let side = if bs.attacker_player == *player { 0 } else { 1 };
            let mut view = bs.battle.view(side);
            // M32-T1: the door exists only for a side that brought a hero.
            view.retreatable = bs.attacker_player == *player || bs.defender_player == Some(*player);
            view
        });
        send(
            tx,
            envelope(Payload::Snapshot {
                view,
                battle: bv,
                events: events.clone(),
            }),
        );
    }
}

async fn handle_conn(socket: WebSocket, registry: Registry) {
    let (mut sink, mut stream) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<Message>();
    tokio::spawn(async move {
        // Writer: every reply and snapshot flows through the channel.
        while let Some(msg) = rx.recv().await {
            if sink.send(msg).await.is_err() {
                break;
            }
        }
    });

    // One reader loop for the whole connection: pings answer inline, the first
    // Create/Join attaches the player, and from then on it forwards intents.
    let mut me: Option<(String, u8)> = None;
    while let Some(msg) = stream.next().await {
        let text = match msg {
            Ok(Message::Text(text)) => text,
            Ok(_) => continue, // control frames never drive the game
            Err(_) => break,
        };
        let env = match serde_json::from_str::<Envelope>(&text) {
            Ok(env) => env,
            Err(_) => {
                send(&tx, error("malformed message"));
                continue;
            }
        };
        if env.protocol != 1 {
            send(&tx, error("unsupported protocol version"));
            continue;
        }
        match env.payload {
            Payload::Ping => send(&tx, envelope(Payload::Pong)),
            Payload::Create { turn_seconds, bot } => {
                if me.is_some() {
                    send(&tx, error("already in a match"));
                    continue;
                }
                let id = uuid::Uuid::new_v4().to_string();
                let mut lm = LiveMatch {
                    id: id.clone(),
                    game: Match::new_two_players(),
                    turn_seconds,
                    deadline: Instant::now() + Duration::from_secs(turn_seconds.max(1) as u64),
                    conns: HashMap::from([(1, tx.clone())]),
                    battle: None,
                    bot,
                };
                lm.game.seed_standard();
                // shortcut: one fixed seed for every match until designed maps
                // arrive; per-match seeds need a reproducible seed on the wire.
                lm.game.seed_wilds(1);
                let view = lm.game.view_for(&id, turn_seconds, 1);
                // Insert before the reply leaves: a joiner arriving right after
                // reading the id can never miss the match.
                registry.lock().unwrap().insert(id.clone(), lm);
                send(
                    &tx,
                    envelope(Payload::Created {
                        match_id: id.clone(),
                        player: 1,
                        view,
                    }),
                );
                me = Some((id, 1));
            }
            Payload::Join { match_id } => {
                if me.is_some() {
                    send(&tx, error("already in a match"));
                    continue;
                }
                let mut matches = registry.lock().unwrap();
                let attach = matches
                    .get_mut(&match_id)
                    .filter(|lm| lm.game.winner.is_none() && !lm.bot && !lm.conns.contains_key(&2))
                    .map(|lm| {
                        lm.conns.insert(2, tx.clone());
                        lm.game.view_for(&match_id, lm.turn_seconds, 2)
                    });
                match attach {
                    Some(view) => {
                        send(
                            &tx,
                            envelope(Payload::Joined {
                                match_id: match_id.clone(),
                                player: 2,
                                view,
                            }),
                        );
                        if let Some(lm) = matches.get_mut(&match_id) {
                            broadcast(lm, vec![]);
                        }
                        me = Some((match_id, 2));
                    }
                    None => send(&tx, error("unknown or full match")),
                }
            }
            payload => {
                // Everything else is a match intent (adventure or battle).
                match &me {
                    Some((match_id, my_player)) => {
                        if let Some(reply) = handle_intent(&registry, match_id, *my_player, payload)
                        {
                            send(&tx, reply);
                        }
                    }
                    None => send(&tx, error("create or join a match first")),
                }
            }
        }
    }
    // Client gone: release the seat, if it had one.
    if let Some((match_id, my_player)) = me {
        if let Some(lm) = registry.lock().unwrap().get_mut(&match_id) {
            lm.conns.remove(&my_player);
        }
    }
}

/// Applies one intent for a connected player and broadcasts the result.
fn handle_intent(
    registry: &Registry,
    match_id: &str,
    my_player: u8,
    payload: Payload,
) -> Option<Envelope> {
    let mut matches = registry.lock().unwrap();
    let lm = matches.get_mut(match_id)?;
    match payload {
        Payload::BattleAuto
        | Payload::BattleDefend
        | Payload::BattleMove { .. }
        | Payload::BattleShoot { .. }
        | Payload::BattleSpell { .. }
        | Payload::BattleStrike { .. }
        | Payload::BattleWait
        | Payload::Retreat => handle_battle(lm, my_player, payload),
        Payload::Build { .. }
        | Payload::Upgrade { .. }
        | Payload::GarrisonTransfer { .. }
        | Payload::Recruit { .. }
        | Payload::HireHero => handle_town(lm, my_player, payload),
        payload => handle_adventure(lm, my_player, payload),
    }
}

/// Town intents (build, recruit): gated by the core turn check; allowed while a
/// battle runs (the battle state never touches towns). Expired turns advance
/// first, exactly like adventure intents.
fn handle_town(lm: &mut LiveMatch, my_player: u8, payload: Payload) -> Option<Envelope> {
    if lm.battle.is_none() && lm.game.winner.is_none() && Instant::now() >= lm.deadline {
        if let Ok(events) = lm.game.apply(Intent::EndTurn) {
            lm.deadline = Instant::now() + Duration::from_secs(lm.turn_seconds.max(1) as u64);
            broadcast(lm, events);
            run_bot_turn(lm);
        }
    }
    let res = match payload {
        Payload::Build { building } => lm.game.build(my_player, &building),
        Payload::HireHero => match lm.game.hire_hero(my_player) {
            Ok(events) => {
                broadcast(lm, events);
                return None;
            }
            Err(reject) => Err(reject),
        },
        Payload::GarrisonTransfer {
            to_garrison,
            unit,
            count,
        } => lm
            .game
            .garrison_transfer(my_player, to_garrison, &unit, count),
        Payload::Recruit { unit, count } => lm.game.recruit(my_player, &unit, count),
        // M21-T1: the upgrade hands back events, so it broadcasts and returns.
        Payload::Upgrade { unit, count } => {
            return match lm.game.upgrade(my_player, &unit, count) {
                Ok(events) => {
                    broadcast(lm, events);
                    None
                }
                Err(reject) => Some(error(&format!("{reject:?}"))),
            }
        }
        _ => Ok(()),
    };
    if let Err(reject) = res {
        return Some(error(&format!("{reject:?}")));
    }
    broadcast(lm, vec![]);
    None
}

/// Battle intents: only the side owning the acting stack may act; when the
/// battle is against a neutral stack, the server greedily plays its turns.
fn handle_battle(lm: &mut LiveMatch, my_player: u8, payload: Payload) -> Option<Envelope> {
    if lm.game.winner.is_some() {
        return Some(error("GameOver"));
    }
    if lm
        .battle
        .as_ref()
        .is_none_or(|bs| bs.attacker_player != my_player && bs.defender_player != Some(my_player))
    {
        return Some(error("not part of this battle"));
    }
    {
        let bs = lm.battle.as_mut().unwrap();
        let my_side = if bs.attacker_player == my_player {
            0
        } else {
            1
        };
        // Round rebuilds can lead with the SERVER-CONTROLLED side (neutral or
        // bot): play its turns at ENTRY too, or a live client deadlocks on the
        // gate below. A live opponent's front stack keeps its turn.
        if (bs.defender_player.is_none() || lm.bot && bs.defender_player == Some(BOT_SEAT))
            && bs.battle.stacks[bs.battle.queue[0]].side != my_side
        {
            bs.battle.play_side_turns(my_side ^ 1);
            bs.battle.check_winner();
        }
    }
    if let Some(winner) = lm.battle.as_ref().unwrap().battle.winner {
        // The auto-played side finished the battle before the human could act.
        let bs = lm.battle.take().unwrap();
        let events = battle_aftermath(lm, bs, winner, None);
        broadcast(lm, events);
        return None;
    }
    if matches!(payload, Payload::Retreat) {
        // M32-T1: only a participant with a HERO can walk away; a neutral's or a
        // garrison's side has nobody to save.
        let Some(bs) = lm.battle.as_ref() else {
            return Some(error("NoBattle"));
        };
        let has_hero = bs.attacker_player == my_player || bs.defender_player == Some(my_player);
        if !has_hero {
            return Some(error("NoHero"));
        }
        let my_side = if bs.attacker_player == my_player {
            0
        } else {
            1
        };
        let bs = lm.battle.take().unwrap();
        // Leaving forfeits the fight: the other side wins it.
        let events = battle_aftermath(lm, bs, my_side ^ 1, Some(my_player));
        broadcast(lm, events);
        return None;
    }
    if matches!(payload, Payload::BattleAuto) {
        // Either participant may quick-resolve the rest of the battle.
        let bs = lm.battle.take().unwrap();
        let mut bs = bs;
        bs.battle.autoplay();
        let winner = bs.battle.winner.unwrap_or(0);
        let events = battle_aftermath(lm, bs, winner, None);
        broadcast(lm, events);
        return None;
    }
    {
        let bs = lm.battle.as_mut().unwrap();
        let front_idx = bs.battle.queue[0];
        let front_side = bs.battle.stacks[front_idx].side;
        let my_side = if bs.attacker_player == my_player {
            0
        } else {
            1
        };
        if front_side != my_side {
            return Some(error("not your stack's turn"));
        }
        let b = &mut bs.battle;
        let is_wait = matches!(payload, Payload::BattleWait);
        // M12: a hero cast is NOT a stack action — the queue must not advance.
        let is_spell = matches!(payload, Payload::BattleSpell { .. });
        // BattleShoot must go through the checked `shoot` (ranged-only, must-melee
        // when an enemy is adjacent); strike_and move are checked in their *_at forms.
        let res = match payload {
            Payload::BattleMove { dest } => b.walk_at(front_idx, dest),
            Payload::BattleStrike { target } => b.strike_at(front_idx, target),
            Payload::BattleShoot { target } => b.shoot_at(front_idx, target),
            Payload::BattleSpell { spell, target } => b.cast_spell(my_side, &spell, target),
            Payload::BattleWait => Ok(()),
            Payload::BattleDefend => b.defend_at(front_idx),
            _ => Ok(()),
        };
        if let Err(reject) = res {
            return Some(error(&format!("{reject:?}")));
        }
        if is_wait {
            // Wait requeues the acting stack itself — advancing would eat the
            // NEXT stack's turn instead.
            b.wait_front();
        } else if !is_spell {
            b.advance();
        }
        if bs.defender_player.is_none() || lm.bot && bs.defender_player == Some(BOT_SEAT) {
            // The neutral side always auto-plays; the bot's side too (the human
            // acts, the bot answers greedily, issue #25).
            b.play_side_turns(1);
        }
        b.check_winner();
    }
    if let Some(winner) = lm.battle.as_ref().unwrap().battle.winner {
        let bs = lm.battle.take().unwrap();
        let events = battle_aftermath(lm, bs, winner, None);
        broadcast(lm, events);
        return None;
    }
    broadcast(lm, vec![]);
    None
}

/// Applies battle aftermath to the adventure: survivor effects and eliminations.
fn battle_aftermath(
    lm: &mut LiveMatch,
    bs: BattleState,
    winner: u8,
    retreat_by: Option<u8>,
) -> Vec<Event> {
    let mut events = vec![];
    // M12: spell points are spent whether the battle was won or lost, so both
    // heroes carry their remainder back to the adventure map.
    lm.game.set_mana(bs.attacker_player, bs.battle.mana[0]);
    if let Some(d) = bs.defender_player {
        lm.game.set_mana(d, bs.battle.mana[1]);
    }
    // Survivor effects and eliminations.
    let survivors = bs.battle.survivors(winner);
    // M32-T1: a retreat is a loss the hero SURVIVES — it goes home empty
    // instead of dying, and only the seat named here gets that treatment.
    let exit = |lm: &mut LiveMatch, player: u8| -> Vec<Event> {
        if retreat_by == Some(player) {
            lm.game.retreat_hero(player)
        } else {
            lm.game.kill_hero(player)
        }
    };
    // XP: the loser's deployment pool, one point per 10 (issue #38).
    let loser_side = if winner == 0 { 1 } else { 0 };
    let dead_pool: u64 = bs
        .battle
        .stacks
        .iter()
        .filter(|s| s.side == loser_side)
        .map(|s| s.initial_pool)
        .sum();
    let winner_player = if winner == 0 {
        Some(bs.attacker_player)
    } else {
        bs.defender_player
    };
    // M22-T3: pillage — a won battle pays the marauders that lived through it.
    if winner == 0 {
        let marauders: u16 = survivors
            .iter()
            .filter(|s| s.unit.kind == "marauders")
            .map(|s| s.count)
            .sum();
        if marauders > 0 {
            lm.game
                .grant_scrap(bs.attacker_player, marauders.saturating_mul(10));
        }
    }
    match bs.encounter {
        Encounter::Dwelling { pos } => {
            if winner == 0 {
                lm.game.set_army(bs.attacker_player, survivors.clone());
                events.extend(lm.game.flag_dwelling(pos, bs.attacker_player));
                lm.game.finish_move(&bs.attacker_hero, pos);
                charge_entry(lm, &bs.attacker_hero, pos);
            } else {
                events.extend(exit(lm, bs.attacker_player));
            }
        }
        Encounter::Neutral { pos } => {
            if winner == 0 {
                lm.game.set_army(bs.attacker_player, survivors.clone());
                lm.game.remove_neutral_at(pos);
                lm.game.finish_move(&bs.attacker_hero, pos);
                charge_entry(lm, &bs.attacker_hero, pos);
            } else {
                events.extend(exit(lm, bs.attacker_player));
            }
        }
        Encounter::GuardPost { pos } => {
            if winner == 0 {
                lm.game.set_army(bs.attacker_player, survivors.clone());
                lm.game.breach_guard_post(pos);
                events.push(Event::GuardPostBreached {
                    pos,
                    player: bs.attacker_player,
                });
                lm.game.finish_move(&bs.attacker_hero, pos);
                charge_entry(lm, &bs.attacker_hero, pos);
            } else {
                events.extend(exit(lm, bs.attacker_player));
            }
        }
        Encounter::EnemyHero { player, pos } => {
            if winner == 0 {
                lm.game.set_army(bs.attacker_player, survivors.clone());
                events.extend(exit(lm, player));
                lm.game.finish_move(&bs.attacker_hero, pos);
                charge_entry(lm, &bs.attacker_hero, pos);
            } else {
                lm.game.set_army(player, survivors);
                events.extend(exit(lm, bs.attacker_player));
            }
        }
        Encounter::Town { pos, .. } => {
            // M15-T1: the town is the prize. Winning takes it (garrison gone,
            // construction abandoned) and plants the hero on its tile; losing
            // leaves it with its owner and kills the attacking hero.
            if winner == 0 {
                lm.game.set_army(bs.attacker_player, survivors.clone());
                events.extend(lm.game.capture_town(pos, bs.attacker_player));
                lm.game.finish_move(&bs.attacker_hero, pos);
                charge_entry(lm, &bs.attacker_hero, pos);
            } else {
                events.extend(exit(lm, bs.attacker_player));
            }
        }
    }
    if let Some(pid) = winner_player {
        if !bs.battle.stacks.is_empty() {
            events.extend(lm.game.award_xp(pid, dead_pool));
        }
    }
    // The adventure turn timer pauses for the battle's whole duration.
    lm.deadline += Instant::now() - bs.paused_at;
    events
}

/// A hero that settles onto a tile pays that tile's entry cost (issue #39).
/// A diagonal arrival pays the tile's base cost, not its 141% (the step's
/// direction is gone by the time the battle is over — M13-T2).
fn charge_entry(lm: &mut LiveMatch, hero: &str, pos: Pos) {
    // M17-T3: the settle charge prices the tile for THIS hero's pathfinding.
    let pathfinding = lm.game.hero(hero).skill_rank(SkillKind::Pathfinding);
    let cost = lm.game.step_cost(pos, pathfinding).unwrap_or_default();
    let game = &mut lm.game;
    if let Some(h) = game
        .players
        .iter_mut()
        .find(|p| p.first_hero().is_some_and(|h| h.name == hero))
        .and_then(|p| p.first_hero_mut())
    {
        h.movement_points = h.movement_points.saturating_sub(cost);
    }
}

/// The bot seat resolves its turn at once whenever the turn hands it over
/// (the human's EndTurn or the timer): ladder intents from the core, with any
/// encounter it opens quick-resolved immediately — the bot never waits on the
/// timer and never sits in a battle (issue #25). No-op without a bot.
fn run_bot_turn(lm: &mut LiveMatch) {
    if !lm.bot
        || lm.game.winner.is_some()
        || lm.battle.is_some()
        || lm.game.current_player() != BOT_SEAT
    {
        return;
    }
    let events = rustlands_core::bot::play_turn(&mut lm.game, BOT_SEAT);
    let pending = events.iter().find_map(|e| match e {
        Event::EncounterPending { pos, kind } => Some((*pos, *kind)),
        _ => None,
    });
    // A single snapshot, published only after its events are true (a pending
    // encounter is settled below before anything reaches the clients).
    let mut all = events;
    if let Some((pos, kind)) = pending {
        let hero_name = lm
            .game
            .players
            .iter()
            .find(|p| p.id == BOT_SEAT)
            .and_then(|p| p.first_hero())
            .map(|h| h.name.clone())
            .unwrap_or_default();
        // Local settle: the bot's battle never becomes a live `BattleState`.
        let mut bs = build_battle(lm, &hero_name, BOT_SEAT, pos, kind);
        bs.battle.autoplay();
        let winner = bs.battle.winner.unwrap_or(0);
        all.extend(battle_aftermath(lm, bs, winner, None));
    }
    broadcast(lm, all);
    // The bot's EndTurn handed the turn back: a fresh clock for the human.
    lm.deadline = Instant::now() + Duration::from_secs(lm.turn_seconds.max(1) as u64);
}

/// Adventure intents (movement, end turn) with the per-turn timer race handled.
fn handle_adventure(lm: &mut LiveMatch, my_player: u8, payload: Payload) -> Option<Envelope> {
    if lm.battle.is_some() {
        return Some(error("a battle is in progress"));
    }
    // Close the race between the deadline and the next sweeper pass.
    if lm.game.winner.is_none() && Instant::now() >= lm.deadline {
        if let Ok(events) = lm.game.apply(Intent::EndTurn) {
            lm.deadline = Instant::now() + Duration::from_secs(lm.turn_seconds.max(1) as u64);
            broadcast(lm, events);
            run_bot_turn(lm);
        }
    }
    if lm.game.current_player() != my_player {
        return Some(error("not your turn"));
    }
    let intent = match payload {
        Payload::Move { dest, hero: wanted } => {
            let hero = wanted.or_else(|| {
                lm.game
                    .players
                    .iter()
                    .find(|p| p.id == my_player)
                    .and_then(|p| p.first_hero())
                    .map(|h| h.name.clone())
            });
            match hero {
                Some(hero) => Intent::Move { hero, dest },
                None => return Some(error("you have no hero left")),
            }
        }
        // M17-T2: the level-up pick is an adventure-phase intent like a move.
        Payload::LevelUp { pick } => Intent::ChooseLevelUp { pick },
        // M20-T2: the chest pick is an adventure-phase intent like a move.
        Payload::Chest { pick } => Intent::ChooseChest { pick },
        Payload::Arena { pick } => Intent::ChooseArena { pick },
        Payload::RecruitAt { pos, count } => Intent::RecruitAt { pos, count },
        Payload::BuyMachine { kind } => Intent::BuyMachine { kind },
        // M19-T4: a map spell is an adventure-phase intent too.
        Payload::Adventure { spell, target } => Intent::CastAdventure { spell, target },
        _ => Intent::EndTurn,
    };
    let is_end_turn = matches!(intent, Intent::EndTurn);
    let mover_hero = lm
        .game
        .players
        .iter()
        .find(|p| p.id == my_player)
        .and_then(|p| p.first_hero())
        .map(|h| h.name.clone())
        .unwrap_or_default();
    match lm.game.apply(intent) {
        Ok(events) => {
            // A fresh clock belongs to the turn's owner: only starting a new turn
            // re-arms the deadline; moving within a turn must not extend it.
            if is_end_turn {
                lm.deadline = Instant::now() + Duration::from_secs(lm.turn_seconds.max(1) as u64);
            }
            // M2: a walk may open a battle — build the state and open it.
            let pending = events.iter().find_map(|e| match e {
                Event::EncounterPending { pos, kind } => Some((*pos, *kind)),
                _ => None,
            });
            if let Some((pos, kind)) = pending {
                lm.battle = Some(build_battle(lm, &mover_hero, my_player, pos, kind));
            }
            broadcast(lm, events);
            if is_end_turn {
                run_bot_turn(lm);
            }
        }
        Err(reject) => return Some(error(&format!("{reject:?}"))),
    }
    None
}

fn build_battle(
    lm: &LiveMatch,
    attacker_hero: &str,
    attacker_player: u8,
    pos: Pos,
    kind: EncounterKind,
) -> BattleState {
    // The hero's real army (per-kind stacks) deploys — M3 composition.
    let army_of = |pid: u8| -> Vec<(u16, rustlands_core::game::Unit)> {
        lm.game
            .players
            .iter()
            .find(|p| p.id == pid)
            .and_then(|p| p.first_hero())
            .map(|h| h.army.iter().map(|s| (s.count, s.unit)).collect())
            .unwrap_or_default()
    };
    // M17-T1: a hero's primary stats ride into the battle; a neutral has none
    // (0/0/1 - plain coefficients and the base spell).
    let hero_stats_of = |pid: u8| -> (i32, i32, i32) {
        lm.game
            .players
            .iter()
            .find(|p| p.id == pid)
            .and_then(|p| p.first_hero())
            .map(|h| h.battle_stats())
            .unwrap_or((0, 0, 1))
    };
    let (attacker_atk, attacker_def, attacker_power) = hero_stats_of(attacker_player);
    // M22-T1: the attacker's gear carries its spirits into the fight.
    let morale_of = |pid: u8| -> i8 {
        lm.game
            .players
            .iter()
            .find(|p| p.id == pid)
            .and_then(|p| p.first_hero())
            .map(|h| h.bonus().morale)
            .unwrap_or(0)
    };
    let attacker = army_of(attacker_player);
    let mut state = match kind {
        EncounterKind::NeutralStack => {
            let (count, unit) = lm
                .game
                .neutrals
                .iter()
                .find(|n| n.pos == pos)
                .map(|n| (n.count, n.unit))
                .unwrap_or((0, battle::unit_kind("raiders")));
            BattleState {
                battle: battle::Battle::new(attacker, vec![(count, unit)]),
                attacker_hero: attacker_hero.to_string(),
                attacker_player,
                defender_player: None,
                encounter: Encounter::Neutral { pos },
                paused_at: Instant::now(),
            }
        }
        EncounterKind::EnemyHero => {
            let defender_player = lm
                .game
                .players
                .iter()
                .filter_map(|p| p.first_hero())
                .find(|h| h.pos == pos)
                .map(|h| h.owner)
                .unwrap_or(2);
            BattleState {
                battle: battle::Battle::new(attacker, army_of(defender_player)),
                attacker_hero: attacker_hero.to_string(),
                attacker_player,
                defender_player: Some(defender_player),
                encounter: Encounter::EnemyHero {
                    player: defender_player,
                    pos,
                },
                paused_at: Instant::now(),
            }
        }
        EncounterKind::GuardPost => {
            // M20-T3: the post's own army is the defender, stat-less like a
            // town's garrison — no hero stands on that wall.
            let army: Vec<(u16, rustlands_core::game::Unit)> = lm
                .game
                .guard_posts
                .iter()
                .find(|p| p.pos == pos)
                .map(|p| p.army.iter().map(|s| (s.count, s.unit)).collect())
                .unwrap_or_default();
            BattleState {
                battle: battle::Battle::new(attacker, army),
                attacker_hero: attacker_hero.to_string(),
                attacker_player,
                // Nobody owns the wall: the server plays its side.
                defender_player: None,
                encounter: Encounter::GuardPost { pos },
                paused_at: Instant::now(),
            }
        }
        EncounterKind::Dwelling => {
            // M25-T2: the dwelling's guards defend it, stat-less like a post.
            let army: Vec<(u16, rustlands_core::game::Unit)> = lm
                .game
                .dwellings
                .iter()
                .find(|d| d.pos == pos)
                .map(|d| d.guards.iter().map(|s| (s.count, s.unit)).collect())
                .unwrap_or_default();
            BattleState {
                battle: battle::Battle::new(attacker, army),
                attacker_hero: attacker_hero.to_string(),
                attacker_player,
                defender_player: None,
                encounter: Encounter::Dwelling { pos },
                paused_at: Instant::now(),
            }
        }
        EncounterKind::EnemyTown => {
            // M15-T1: the town's garrison is the defending army; the owner is
            // the seat the battle is fought against.
            let owner = lm
                .game
                .towns
                .iter()
                .find(|t| t.pos == pos)
                .map(|t| t.owner)
                .unwrap_or(2);
            let garrison: Vec<(u16, rustlands_core::game::Unit)> = lm
                .game
                .towns
                .iter()
                .find(|t| t.pos == pos)
                .map(|t| t.garrison.iter().map(|s| (s.count, s.unit)).collect())
                .unwrap_or_default();
            BattleState {
                battle: battle::Battle::new(attacker, garrison),
                attacker_hero: attacker_hero.to_string(),
                attacker_player,
                defender_player: Some(owner),
                encounter: Encounter::Town { pos },
                paused_at: Instant::now(),
            }
        }
    };
    // A hero's stats empower its side (M17-T1); neutrals stay plain.
    state
        .battle
        .set_hero_stats(0, attacker_atk, attacker_def, attacker_power)
        .expect("side 0 is a valid battle side");
    if let Some(d) = state.defender_player {
        // A town has no hero on its walls: the garrison fights at its base
        // stats plus whatever the fortifications add, never a hero's numbers
        // (M15-T2).
        let (atk, def, power) = match state.encounter {
            Encounter::Town { .. } => (0, 0, 1),
            _ => hero_stats_of(d),
        };
        state
            .battle
            .set_hero_stats(1, atk, def, power)
            .expect("side 1 is a valid battle side");
    }
    // M30: the machines ride into the battle with the hero that carries them.
    let machines_of = |pid: u8| -> Vec<rustlands_core::game::MachineKind> {
        lm.game
            .players
            .iter()
            .find(|p| p.id == pid)
            .and_then(|p| p.first_hero())
            .map(|h| h.machines.clone())
            .unwrap_or_default()
    };
    state.battle.set_machines(0, machines_of(attacker_player));
    if let Some(d) = state.defender_player {
        state.battle.set_machines(1, machines_of(d));
    }
    // M22-T1: the bag's morale rides the battle's own channel.
    let attacker_morale = morale_of(attacker_player);
    if attacker_morale != 0 {
        let _ = state.battle.set_morale_bonus(0, attacker_morale);
    }
    if let Some(d) = state.defender_player {
        let defender_morale = morale_of(d);
        if defender_morale != 0 {
            let _ = state.battle.set_morale_bonus(1, defender_morale);
        }
    }
    // M15-T2: the walls stiffen the garrison, on top of the stats channel.
    if let Encounter::Town { pos } = state.encounter {
        if let Some(t) = lm.game.towns.iter().find(|t| t.pos == pos) {
            let _ = state
                .battle
                .set_defense_bonus(1, rustlands_core::game::defense_bonus(t));
            // M22-T2: and they stand ON the board — one level per fortification.
            // `contains` rather than a hand-rolled `iter().any` (clippy).
            let level = if t.buildings.contains(&"castle") {
                3
            } else if t.buildings.contains(&"citadel") {
                2
            } else if t.buildings.contains(&"fort") {
                1
            } else {
                0
            };
            state.battle.set_siege(level);
        }
    }
    // M12: each hero's spell points ride into the battle (a neutral has none).
    let mana_of = |pid: u8| -> (u16, u16) {
        lm.game
            .players
            .iter()
            .find(|p| p.id == pid)
            .and_then(|p| p.first_hero())
            .map(|h| (h.mana, h.mana_max()))
            .unwrap_or((0, 0))
    };
    let (mana0, max0) = mana_of(attacker_player);
    let _ = state.battle.set_mana(0, mana0, max0);
    if let Some(d) = state.defender_player {
        let (mana1, max1) = mana_of(d);
        let _ = state.battle.set_mana(1, mana1, max1);
    }
    // M19-T1: each hero's book rides into the battle; a neutral and a town
    // garrison have none (no hero stands on those walls).
    let spells_of = |pid: u8| -> Vec<rustlands_core::game::SpellKind> {
        lm.game
            .players
            .iter()
            .find(|p| p.id == pid)
            .and_then(|p| p.first_hero())
            .map(|h| h.spells.clone())
            .unwrap_or_default()
    };
    let _ = state.battle.set_spells(0, &spells_of(attacker_player));
    if let Some(d) = state.defender_player {
        let book = match state.encounter {
            Encounter::Town { .. } => vec![],
            _ => spells_of(d),
        };
        let _ = state.battle.set_spells(1, &book);
    }
    state
}

pub async fn run() -> std::io::Result<()> {
    let app = build_router();
    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    axum::serve(listener, app).await
}

#[cfg(test)]
mod unit {
    use super::*;

    fn live_match() -> LiveMatch {
        LiveMatch {
            id: "t1".into(),
            game: Match::new_two_players(),
            turn_seconds: 60,
            deadline: Instant::now() + Duration::from_secs(60),
            conns: HashMap::new(),
            battle: None,
            bot: false,
        }
    }

    fn seed_garrison(lm: &mut LiveMatch, player: u8, count: u16) -> Pos {
        let t = lm
            .game
            .towns
            .iter_mut()
            .find(|t| t.owner == player)
            .expect("the seat owns a town");
        t.garrison = vec![rustlands_core::game::HeroStack {
            unit: rustlands_core::game::RAIDER,
            count,
        }];
        t.pos
    }

    #[test]
    fn a_siege_deploys_the_town_garrison_as_the_defender() {
        // M15-T1: the army behind the walls is the town's garrison, not a hero.
        let mut lm = live_match();
        let pos = seed_garrison(&mut lm, 2, 4);
        let bs = build_battle(&lm, "Ash", 1, pos, EncounterKind::EnemyTown);
        assert_eq!(bs.defender_player, Some(2));
        let defenders: Vec<String> = bs
            .battle
            .stacks
            .iter()
            .filter(|s| s.side == 1)
            .map(|s| format!("{} {}", s.count, s.unit.kind))
            .collect();
        assert_eq!(defenders, vec!["4 raiders".to_string()]);
    }

    /// M20-T3: a post's army is the defender, and a win opens the pass.
    #[test]
    fn a_won_post_battle_breaches_the_pass() {
        let mut lm = live_match();
        let pos = Pos { x: 6, y: 6 };
        lm.game.place_guard_post(
            vec![rustlands_core::game::HeroStack {
                unit: rustlands_core::game::RAIDER,
                count: 2,
            }],
            pos,
        );
        let bs = build_battle(&lm, "Ash", 1, pos, EncounterKind::GuardPost);
        assert_eq!(bs.defender_player, None, "nobody owns the wall");
        let defenders: Vec<String> = bs
            .battle
            .stacks
            .iter()
            .filter(|s| s.side == 1)
            .map(|s| format!("{} {}", s.count, s.unit.kind))
            .collect();
        assert_eq!(defenders, vec!["2 raiders".to_string()]);
        let events = battle_aftermath(&mut lm, bs, 0, None);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::GuardPostBreached { .. })),
            "no breach in {events:?}"
        );
        assert!(lm.game.guard_posts.iter().all(|p| p.breached));
    }

    /// M20-T3: a lost battle leaves the wall standing.
    #[test]
    fn a_lost_post_battle_leaves_the_wall() {
        let mut lm = live_match();
        let pos = Pos { x: 6, y: 6 };
        lm.game.place_guard_post(
            vec![rustlands_core::game::HeroStack {
                unit: rustlands_core::game::RAIDER,
                count: 9,
            }],
            pos,
        );
        let bs = build_battle(&lm, "Ash", 1, pos, EncounterKind::GuardPost);
        battle_aftermath(&mut lm, bs, 1, None);
        assert!(
            lm.game.guard_posts.iter().all(|p| !p.breached),
            "the pass opened on a loss"
        );
    }

    #[test]
    fn a_won_siege_captures_the_town_and_plants_the_hero() {
        let mut lm = live_match();
        let pos = seed_garrison(&mut lm, 2, 1);
        let bs = build_battle(&lm, "Ash", 1, pos, EncounterKind::EnemyTown);
        let events = battle_aftermath(&mut lm, bs, 0, None);
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::TownCaptured { .. })),
            "no capture in {events:?}"
        );
        let town = lm.game.towns.iter().find(|t| t.pos == pos).unwrap();
        assert_eq!(town.owner, 1, "the town changed hands");
        assert!(town.garrison.is_empty(), "the garrison died with the walls");
        assert_eq!(lm.game.hero("Ash").pos, pos, "the hero stands in its prize");
    }

    #[test]
    fn a_lost_siege_kills_the_attacker_and_leaves_the_town() {
        let mut lm = live_match();
        let pos = seed_garrison(&mut lm, 2, 9);
        let bs = build_battle(&lm, "Ash", 1, pos, EncounterKind::EnemyTown);
        battle_aftermath(&mut lm, bs, 1, None);
        let town = lm.game.towns.iter().find(|t| t.pos == pos).unwrap();
        assert_eq!(town.owner, 2, "the town stays with its owner");
        assert_eq!(town.garrison.len(), 1, "the defenders survive on paper");
        assert!(
            lm.game
                .players
                .iter()
                .all(|p| p.heroes.is_empty() || p.first_hero().unwrap().name != "Ash"),
            "the attacking hero is gone"
        );
    }

    #[test]
    fn the_walls_stiffen_the_garrison_in_a_siege() {
        // M15-T2: the fortification chain adds defence to the defending side
        // through the same channel a hero's level uses.
        for (chain, want) in [
            (vec![], 0),
            (vec!["fort"], 2),
            (vec!["fort", "citadel"], 4),
            (vec!["fort", "citadel", "castle"], 6),
        ] {
            let mut lm = live_match();
            let pos = seed_garrison(&mut lm, 2, 4);
            {
                let t = lm.game.towns.iter_mut().find(|t| t.pos == pos).unwrap();
                for b in &chain {
                    t.buildings.push(Box::leak(b.to_string().into_boxed_str()));
                }
            }
            let bs = build_battle(&lm, "Ash", 1, pos, EncounterKind::EnemyTown);
            assert_eq!(
                bs.battle.hero_stats[1].1, want,
                "defence bonus for {chain:?}"
            );
        }
    }

    /// A battle the human just opened on a lone raider: the raider's speed 4
    /// leads the queue ahead of the human's speed-3 riflemen.
    fn registry_with_defender_led_battle() -> (Registry, String) {
        let pos = rustlands_core::game::Pos { x: 0, y: 1 };
        let mut lm = LiveMatch {
            id: "t1".into(),
            game: Match::new_two_players(),
            turn_seconds: 60,
            deadline: Instant::now() + Duration::from_secs(60),
            conns: HashMap::new(),
            battle: None,
            bot: false,
        };
        lm.battle = Some(BattleState {
            battle: rustlands_core::battle::Battle::new(
                vec![(10, rustlands_core::game::RIFLEMAN)],
                vec![(1, rustlands_core::game::WOLF)],
            ),
            attacker_hero: "Ash".into(),
            attacker_player: 1,
            defender_player: None,
            encounter: Encounter::Neutral { pos },
            paused_at: Instant::now(),
        });
        let registry: Registry = Arc::new(Mutex::new(HashMap::new()));
        registry.lock().unwrap().insert("t1".into(), lm);
        (registry, "t1".into())
    }

    #[test]
    fn a_defender_led_queue_does_not_gate_the_live_client() {
        // Before the entry auto-play fix, the rebuilt-queue gate answered
        // "not your stack's turn" forever: nothing lived to advance the front.
        let (registry, id) = registry_with_defender_led_battle();
        let mut matches = registry.lock().unwrap();
        let lm = matches.get_mut(&id).unwrap();
        let front = {
            let bs = lm.battle.as_ref().unwrap();
            assert_eq!(
                bs.battle.stacks[bs.battle.queue[0]].side, 1,
                "fixture: the faster defender must lead"
            );
            1
        };
        let _ = front;
        // A live client acts on the front-owned-by-defender battle: no gate error.
        let reply = handle_battle(lm, 1, Payload::BattleDefend);
        assert!(
            reply.is_none(),
            "a defender-led queue must autoplay, not error: {reply:?}"
        );
        let bs = lm
            .battle
            .as_ref()
            .expect("the battle continues after one defend");
        // The front MUST now belong to the live client's side: the entry
        // auto-play consumed the wolf's turn and the defend landed on the
        // human's stack (an unautoplayed defend would have hit the wolf).
        assert_eq!(
            bs.battle.stacks[bs.battle.queue[0]].side, 0,
            "the queue front never reached the human's stack"
        );
        for s in &bs.battle.stacks {
            if s.side == 1 {
                assert!(
                    !s.defending,
                    "the defend must land on the client's stack, not the wolf"
                );
            } else {
                assert!(s.defending, "the live client's stack did not defend");
            }
        }
    }
}
