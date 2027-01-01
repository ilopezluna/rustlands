use std::time::Duration;

use cucumber::{given, then, when, World};
use futures_util::{SinkExt, StreamExt};
use rustlands_core::battle::BattleView;
use rustlands_core::game::{MatchView, Pos};
use rustlands_core::{Envelope, Payload};
use rustlands_server::build_router_opts;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;

/// A synthetic WebSocket player speaking the versioned envelope protocol.
#[derive(Debug)]
pub struct Party {
    out: mpsc::UnboundedSender<Message>,
    inbox: tokio::sync::Mutex<mpsc::UnboundedReceiver<Message>>,
}

impl Party {
    async fn connect(url: &str) -> Self {
        let (socket, _) = tokio_tungstenite::connect_async(url).await.unwrap();
        let (mut sink, mut stream) = socket.split();
        let (out, mut out_rx) = mpsc::unbounded_channel::<Message>();
        let (in_tx, in_rx) = mpsc::unbounded_channel::<Message>();
        tokio::spawn(async move {
            while let Some(msg) = out_rx.recv().await {
                if sink.send(msg).await.is_err() {
                    break;
                }
            }
        });
        tokio::spawn(async move {
            while let Some(Ok(msg)) = stream.next().await {
                let _ = in_tx.send(msg);
            }
        });
        Self {
            out,
            inbox: tokio::sync::Mutex::new(in_rx),
        }
    }

    async fn send(&self, payload: &Payload) {
        let env = Envelope {
            protocol: 1,
            payload: payload.clone(),
        };
        self.out
            .send(Message::text(serde_json::to_string(&env).unwrap()))
            .unwrap();
    }

    /// Next protocol envelope within `timeout`, or None.
    async fn recv(&self, timeout: Duration) -> Option<Payload> {
        self.recv_where(timeout, |_| true).await
    }

    /// Next protocol envelope within `timeout` that satisfies `predicate`, or None.
    async fn recv_where(
        &self,
        timeout: Duration,
        predicate: impl Fn(&Payload) -> bool,
    ) -> Option<Payload> {
        let mut inbox = self.inbox.lock().await;
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                return None;
            }
            match tokio::time::timeout(remaining, inbox.recv()).await {
                Ok(Some(Message::Text(text))) => {
                    if let Ok(env) = serde_json::from_str::<Envelope>(&text) {
                        if predicate(&env.payload) {
                            return Some(env.payload);
                        }
                    }
                    // non-matching or non-protocol text: keep waiting
                }
                Ok(Some(_)) => continue,
                Ok(None) => return None,
                Err(_) => return None,
            }
        }
    }
}

#[derive(Debug, Default, World)]
pub struct WSWorld {
    ws_url: Option<String>,
    creator: Option<Party>,
    joiner: Option<Party>,
    views: Vec<MatchView>,
    battle_seen: bool,
    battle_view: Option<BattleView>,
    last_battle_none: bool,
    last_view: Option<MatchView>,
    last_pong: bool,
    match_id: Option<String>,
    bot: bool,
    last_join_error: bool,
    last_battle_seen: bool,
    last_error: Option<String>,
    last_acting: Option<String>,
}

/// Sends on the party whose step text names it — no silent defaults.
/// Field borrows keep the caller free to mutate other `WSWorld` fields.
fn party_of<'a>(player: u8, creator: &'a Option<Party>, joiner: &'a Option<Party>) -> &'a Party {
    match (player, creator, joiner) {
        (1, Some(p), _) => p,
        (2, _, Some(p)) => p,
        (n, _, _) => panic!("no party connected for player {n}"),
    }
}

async fn connect_party(w: &mut WSWorld) -> Party {
    Party::connect(w.ws_url.as_ref().unwrap()).await
}

#[given("a running server")]
async fn running_server(w: &mut WSWorld) {
    running_server_opts(w, true).await;
}

#[given("a running server without the sweeper")]
async fn running_server_no_sweeper(w: &mut WSWorld) {
    running_server_opts(w, false).await;
}

// expiry.feature
async fn running_server_opts(w: &mut WSWorld, sweep: bool) {
    if w.ws_url.is_some() {
        return;
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, build_router_opts(sweep)).await });
    w.ws_url = Some(format!("ws://{addr}/ws"));
}

#[when("a client sends a ping over WebSocket")]
async fn ping(w: &mut WSWorld) {
    let party = connect_party(w).await;
    party.send(&Payload::Ping).await;
    w.last_pong = matches!(
        party.recv(Duration::from_secs(2)).await,
        Some(Payload::Pong)
    );
}

#[then("the client receives a pong")]
async fn pong(w: &mut WSWorld) {
    assert!(w.last_pong, "expected Pong after Ping");
}

/// expiry.feature
#[given(regex = r#"a live match with a (\d+)-second per-turn timer"#)]
async fn live_match(w: &mut WSWorld, turn_seconds: u16) {
    running_server(w).await;
    let creator = connect_party(w).await;
    creator
        .send(&Payload::Create {
            turn_seconds,
            bot: false,
        })
        .await;
    match creator.recv(Duration::from_secs(2)).await {
        Some(Payload::Created {
            match_id,
            view: first_view,
            ..
        }) => {
            w.match_id = Some(match_id.clone());
            // The created snapshot is the first view: keep it for assertions
            // that need the seeded state (terrain classes, M9-T1).
            w.last_view = Some(first_view);

            let joiner = connect_party(w).await;
            joiner.send(&Payload::Join { match_id }).await;
            match joiner.recv(Duration::from_secs(2)).await {
                Some(Payload::Joined { .. }) => {}
                other => panic!("expected Joined, got {other:?}"),
            }
            w.creator = Some(creator);
            w.joiner = Some(joiner);
        }
        other => panic!("expected Created, got {other:?}"),
    }
}

#[given(regex = r#"the turn deadline has passed"#)]
async fn deadline_passed(_w: &mut WSWorld) {
    // With the sweeper disabled nothing else can act in this window: waiting
    // past a 1s deadline is deterministic here (issue #30).
    tokio::time::sleep(Duration::from_millis(1400)).await;
}

#[when(regex = r#"player (\d+) moves onto \((\d+),(\d+)\)"#)]
async fn moves_once(w: &mut WSWorld, player: u8, col: u8, row: u8) {
    let party = party_of(player, &w.creator, &w.joiner);
    party
        .send(&Payload::Move {
            dest: rustlands_core::game::Pos { x: col, y: row },
            hero: None,
        })
        .await;
    let mut views = vec![];
    w.last_error = None;
    for _ in 0..10 {
        match party.recv(Duration::from_secs(1)).await {
            Some(Payload::Snapshot { view, .. }) => views.push(view),
            Some(Payload::Error { reason, .. }) => w.last_error = Some(reason),
            Some(_) => {}
            None => continue,
        }
    }
    w.views = views;
    w.last_view = w.views.last().cloned();
}

#[then(regex = r"the view's terrain string encodes (\d+) rough and (\d+) blocked tiles")]
async fn terrain_encoded_wire(w: &mut WSWorld, rough: usize, blocked: usize) {
    let v = w
        .last_view
        .as_ref()
        .expect("no snapshot to check terrain on");
    // The wilds beyond the home region are generated, so the pinned counts are
    // the home region's (M13-T1): x < 16, y < 16 of the 36x36 grid.
    let t = v.terrain.as_deref().expect("terrain in the view");
    let w36 = v.map_w as usize;
    let home: String = (0..16)
        .flat_map(|x| (0..16).map(move |y| (x, y)))
        .map(|(x, y)| t.chars().nth(x * w36 + y).unwrap_or('?'))
        .collect();
    let r = home.chars().filter(|c| *c == '=').count();
    let b = home.chars().filter(|c| *c == 'x').count();
    assert_eq!(
        (r, b),
        (rough, blocked),
        "seeded terrain classes mismatch: {}",
        home
    );
}

#[then(regex = r"the view reports a (\d+)x(\d+) map")]
async fn map_dims_wire(w: &mut WSWorld, width: u8, height: u8) {
    let v = w.last_view.as_ref().expect("no snapshot to check dims on");
    assert_eq!((v.map_w, v.map_h), (width, height));
    let t = v.terrain.as_deref().expect("terrain in the view");
    assert_eq!(
        t.len(),
        width as usize * height as usize,
        "one mark per tile"
    );
}

#[then("the move is rejected")]
async fn move_rejected(w: &mut WSWorld) {
    // Exactly the out-of-turn gate: an unrelated error must not pass this step.
    assert_eq!(
        w.last_error.as_deref(),
        Some("not your turn"),
        "the stale move was rejected for the wrong reason: {:?}",
        w.last_error
    );
}

#[then(regex = r#"player (\d+)'s hero is still at \((\d+),(\d+)\)"#)]
async fn hero_still_at(w: &mut WSWorld, player: u8, col: u8, row: u8) {
    let v = w
        .last_view
        .as_ref()
        .expect("no snapshot to check the hero on");
    let hero = v
        .players
        .iter()
        .find(|p| p.id == player)
        .expect("player in view")
        .hero
        .as_ref()
        .expect("hero alive");
    assert_eq!(
        (hero.pos.x, hero.pos.y),
        (col, row),
        "the rejected move actually moved the hero"
    );
}

#[when("no player acts before the deadline")]
async fn nothing_acts(w: &mut WSWorld) {
    // Only the sweeper can advance this turn; wait bounded for its broadcast.
    let creator = w.creator.as_ref().unwrap();
    let views = &mut w.views;
    let deadline = std::time::Instant::now() + Duration::from_secs(6);
    let mut found = false;
    while !found && std::time::Instant::now() < deadline {
        match creator.recv(Duration::from_millis(500)).await {
            Some(Payload::Snapshot { view, .. }) => {
                found = view.current_player == 2;
                views.push(view);
            }
            Some(_) => {}
            None => continue,
        }
    }
    assert!(
        found,
        "the sweeper never advanced the expired turn (no snapshot with current player 2 in 6s)"
    );
}

#[then(regex = r#"player (\d+) becomes the current player"#)]
async fn current_player_is(w: &mut WSWorld, player: u8) {
    assert!(
        w.views.iter().any(|v| v.current_player == player),
        "no snapshot shows player {player} as current; got {:?}",
        w.views
    );
}

#[when(regex = r#"player (\d+) walks onto the seeded neutral at \((\d+),(\d+)\)"#)]
async fn walk_into_neutral(w: &mut WSWorld, player: u8, col: u8, row: u8) {
    walk_and_capture_battle(w, player, col, row).await;
}

#[when(regex = r#"player (\d+) hunts the enemy hero down at \((\d+),(\d+)\)"#)]
async fn hunt_enemy_hero(w: &mut WSWorld, player: u8, col: u8, row: u8) {
    walk_and_capture_battle(w, player, col, row).await;
}

/// Walks `player` onto `(col,row)` and keeps reading until the snapshot that
/// actually carries the running battle (the encounter opener).
async fn walk_and_capture_battle(w: &mut WSWorld, player: u8, col: u8, row: u8) {
    let party = party_of(player, &w.creator, &w.joiner);
    party
        .send(&Payload::Move {
            dest: rustlands_core::game::Pos { x: col, y: row },
            hero: None,
        })
        .await;
    // Earlier broadcasts (join, timer) may still sit in the queue; read until the
    // snapshot that actually carries the running battle.
    let mut seen = vec![];
    for _ in 0..5 {
        match party.recv(Duration::from_secs(3)).await {
            Some(Payload::Snapshot {
                view,
                battle,
                events,
                ..
            }) => {
                if battle.is_some() {
                    w.battle_seen = true;
                    w.battle_view = battle;
                    w.last_view = Some(view);
                    break;
                }
                let hero = view
                    .players
                    .iter()
                    .find(|p| p.id == 1)
                    .and_then(|p| p.hero.clone())
                    .map(|h| format!("{}@{},{}", h.name, h.pos.x, h.pos.y))
                    .unwrap_or_default();
                seen.push(format!(
                    "snap-none hero:{hero} events:{}",
                    serde_json::to_string(&events).unwrap_or_default()
                ));
            }
            Some(_) => seen.push("msg".to_string()),
            None => seen.push("timeout".to_string()),
        }
    }
    if !w.battle_seen {
        panic!("no battle view arrived; saw: {seen:?}");
    }
}

#[then("a battle has started")]
async fn battle_started(w: &mut WSWorld) {
    assert!(
        w.battle_seen,
        "no snapshot after the walk carried a battle view"
    );
}

#[then("the defending side fields an army, not neutrals")]
async fn defender_is_an_army(w: &mut WSWorld) {
    let bv = w.battle_view.as_ref().expect("no battle view captured");
    let kinds: Vec<&str> = bv
        .stacks
        .iter()
        .filter(|s| s.side == 1 && s.count > 0)
        .map(|s| s.kind.as_str())
        .collect();
    // M24-T3: the bot is the Swarm seat — its starter ranks are raiders.
    assert!(
        kinds.contains(&"raiders"),
        "the defending side must field the bot's raiders, got {kinds:?}"
    );
}

#[when("player 1 quick-resolves the battle")]
async fn quick_resolve(w: &mut WSWorld) {
    let creator = w.creator.as_ref().unwrap();
    creator.send(&Payload::BattleAuto).await;
    // The aftermath broadcast detaches the battle and shows the effects.
    for _ in 0..5 {
        match creator.recv(Duration::from_secs(3)).await {
            Some(Payload::Snapshot { view, battle, .. }) => {
                if battle.is_none() {
                    w.last_battle_none = true;
                    w.last_view = Some(view);
                    break;
                }
            }
            _ => break,
        }
    }
}

#[then(regex = r#"the battle ends with player (\d+) standing on \((\d+),(\d+)\)"#)]
async fn battle_won_effects(w: &mut WSWorld, player: u8, col: u8, row: u8) {
    let v = w.last_view.as_ref().unwrap();
    let me = v.players.iter().find(|p| p.id == player).unwrap();
    let hero = me.hero.as_ref().unwrap();
    assert_eq!((hero.pos.x, hero.pos.y), (col, row));
    assert!(w.last_battle_none, "battle was not closed");
}

#[then(regex = r#"the battle view lists attacker stacks "([^"]+?)""#)]
async fn battle_view_stacks(w: &mut WSWorld, expected: String) {
    let bv = w.battle_view.as_ref().expect("no battle view captured");
    let got = bv
        .stacks
        .iter()
        .filter(|s| s.side == 0)
        .map(|s| format!("{} {}", s.count, s.kind))
        .collect::<Vec<_>>()
        .join(", ");
    assert_eq!(got, expected, "the encounter did not deploy the full army");
}

#[then(regex = r#"player (\d+)'s army reads "([^"]+?)""#)]
async fn army_reads(w: &mut WSWorld, player: u8, expected: String) {
    let v = w.last_view.as_ref().unwrap();
    let hero = v
        .players
        .iter()
        .find(|p| p.id == player)
        .unwrap()
        .hero
        .as_ref()
        .unwrap();
    let got = hero
        .army
        .iter()
        .map(|s| format!("{} {}", s.count, s.kind))
        .collect::<Vec<_>>()
        .join("; ");
    assert_eq!(got, expected, "surviving army differs after the aftermath");
}

#[when(regex = r#"player (\d+) builds the ([a-z_]+)$"#)]
async fn builds_over_wire(w: &mut WSWorld, player: u8, building: String) {
    party_of(player, &w.creator, &w.joiner)
        .send(&Payload::Build {
            building: building.clone(),
        })
        .await;
    // M11-T1: the build queues — the visible change is the town's `queued`
    // field, not the buildings list (that follows at the day rollover).
    let shown = move |v: &MatchView| {
        v.towns
            .iter()
            .any(|t| t.owner == player && t.queued.as_deref() == Some(building.as_str()))
    };
    wait_town_snapshot(w, player, shown).await;
}

#[when(regex = r#"player (\d+) recruits (\d+) ([a-z]+)$"#)]
async fn recruits_over_wire(w: &mut WSWorld, player: u8, count: u16, unit: String) {
    let kind = unit.clone();
    party_of(player, &w.creator, &w.joiner)
        .send(&Payload::Recruit { unit, count })
        .await;
    wait_town_snapshot(w, player, move |v: &MatchView| {
        v.towns
            .iter()
            .find(|t| t.owner == player)
            .map(|t| {
                t.garrison
                    .iter()
                    .filter(|s| s.kind == kind)
                    .map(|s| s.count)
                    .sum::<u16>()
            })
            .unwrap_or(0)
            >= count
    })
    .await;
}

/// M15-T3: hire a hero over the socket; waits for the snapshot that SHOWS one.
#[when(regex = r#"player (\d+) hires a hero$"#)]
async fn hires_over_wire(w: &mut WSWorld, player: u8) {
    party_of(player, &w.creator, &w.joiner)
        .send(&Payload::HireHero)
        .await;
    wait_town_snapshot(w, player, move |v: &MatchView| {
        v.players
            .iter()
            .find(|p| p.id == player)
            .is_some_and(|p| p.hero.is_some())
    })
    .await;
}

#[then(regex = r#"player (\d+) fields no hero$"#)]
async fn fields_no_hero(w: &mut WSWorld, player: u8) {
    let v = w.last_view.as_ref().expect("no snapshot yet");
    assert!(
        v.players
            .iter()
            .find(|p| p.id == player)
            .is_some_and(|p| p.hero.is_none()),
        "player {player} still fields a hero"
    );
}

#[then(regex = r#"player (\d+) fields a hero again$"#)]
async fn fields_a_hero_again(w: &mut WSWorld, player: u8) {
    let v = w.last_view.as_ref().expect("no snapshot yet");
    assert!(
        v.players
            .iter()
            .find(|p| p.id == player)
            .is_some_and(|p| p.hero.is_some()),
        "player {player} fields no hero"
    );
}

#[then("the match is still running")]
async fn match_still_running(w: &mut WSWorld) {
    let v = w.last_view.as_ref().expect("no snapshot yet");
    assert_eq!(v.winner, None, "the match is over");
}

/// M11-T2: a garrison transfer over the socket; waits for the snapshot that
/// SHOWS the stack on the other side (a stale view must not satisfy the Then).
#[when(
    regex = r#"player (\d+) moves (\d+) ([a-z]+) from the (army|garrison) to the (garrison|army)"#
)]
async fn transfers_over_wire(
    w: &mut WSWorld,
    player: u8,
    count: u16,
    unit: String,
    from: String,
    _to: String,
) {
    let to_garrison = from == "army";
    let kind = unit.clone();
    party_of(player, &w.creator, &w.joiner)
        .send(&Payload::GarrisonTransfer {
            to_garrison,
            unit,
            count,
        })
        .await;
    wait_town_snapshot(w, player, move |v: &MatchView| {
        if to_garrison {
            v.towns
                .iter()
                .find(|t| t.owner == player)
                .is_some_and(|t| t.garrison.iter().any(|s| s.kind == kind))
        } else {
            v.players
                .iter()
                .find(|p| p.id == player)
                .and_then(|p| p.hero.as_ref())
                .is_some_and(|h| {
                    h.army
                        .iter()
                        .find(|s| s.kind == kind)
                        .is_some_and(|s| s.count >= count)
                })
        }
    })
    .await;
}

/// Waits for a snapshot that SHOWS the requested town change (issue #30):
/// unrelated snapshots are ignored, an action error fails early, and the
/// timeout is a failure bound, never evidence the action finished.
async fn wait_town_snapshot(w: &mut WSWorld, player: u8, expect: impl Fn(&MatchView) -> bool) {
    let party = party_of(player, &w.creator, &w.joiner);
    let deadline = std::time::Instant::now() + Duration::from_secs(8);
    loop {
        if std::time::Instant::now() >= deadline {
            panic!("expected town snapshot never arrived within 8s");
        }
        match party.recv(Duration::from_millis(500)).await {
            // The town state is visible in every snapshot, battle or not.
            Some(Payload::Snapshot { view, .. }) => {
                if expect(&view) {
                    w.last_view = Some(view);
                    return;
                }
                w.views.push(view);
            }
            Some(Payload::Error { reason, .. }) => panic!("town action rejected: {reason}"),
            Some(_) => {}
            None => continue,
        }
    }
}

#[then(regex = r#"the snapshot lists player (\d+)'s town as "([^"]+?)""#)]
async fn town_lists_wire(w: &mut WSWorld, player: u8, expected: String) {
    // Fog (M13-T3) withholds another seat's town, so when the last snapshot was
    // built for the other side, read the seat's OWN next snapshot instead.
    let mut v = w.last_view.as_ref().unwrap().clone();
    if !v.towns.iter().any(|t| t.owner == player) {
        let party = party_of(player, &w.creator, &w.joiner);
        v = match party
            .recv_where(Duration::from_secs(2), |p| {
                matches!(p, Payload::Snapshot { .. })
            })
            .await
        {
            Some(Payload::Snapshot { view, .. }) => view,
            other => panic!("no snapshot for player {player}: {other:?}"),
        };
        w.last_view = Some(v.clone());
    }
    let got = v
        .towns
        .iter()
        .find(|t| t.owner == player)
        .unwrap()
        .buildings
        .join(", ");
    assert_eq!(got, expected);
}

#[then(regex = r#"the snapshot shows player (\d+)'s garrison holding "([^"]*)""#)]
async fn garrison_holding_wire(w: &mut WSWorld, player: u8, expected: String) {
    let v = w.last_view.as_ref().unwrap();
    let got = v
        .towns
        .iter()
        .find(|t| t.owner == player)
        .unwrap()
        .garrison
        .iter()
        .map(|s| format!("{} {}", s.count, s.kind))
        .collect::<Vec<_>>()
        .join("; ");
    assert_eq!(got, expected);
}

#[then(regex = r#"player (\d+)'s stock reads (\d+) scrap, (\d+) cells"#)]
async fn stock_wire(w: &mut WSWorld, player: u8, scrap: u16, cells: u16) {
    let v = w.last_view.as_ref().unwrap();
    let me = v.players.iter().find(|p| p.id == player).unwrap();
    assert_eq!((me.scrap, me.cells), (scrap, cells));
}

/// bot-over-wire.feature
#[given(regex = r#"a live bot match with a (\d+)-second per-turn timer"#)]
async fn live_bot_match(w: &mut WSWorld, turn_seconds: u16) {
    running_server(w).await;
    let creator = connect_party(w).await;
    creator
        .send(&Payload::Create {
            turn_seconds,
            bot: true,
        })
        .await;
    match creator.recv(Duration::from_secs(2)).await {
        Some(Payload::Created { match_id, .. }) => {
            w.match_id = Some(match_id);
            w.bot = true;
            w.creator = Some(creator);
        }
        other => panic!("expected Created, got {other:?}"),
    }
}

/// Reads queued snapshots after a turn end; the LAST one is the settled state
/// (for bot matches the bot's own turn follows the human's EndTurn).
#[when("player 1 ends their turn")]
async fn ends_turn_wire(w: &mut WSWorld) {
    let party = party_of(1, &w.creator, &w.joiner);
    party.send(&Payload::EndTurn).await;
    let mut views = vec![];
    let mut battle_seen = false;
    for _ in 0..5 {
        match party.recv(Duration::from_secs(2)).await {
            Some(Payload::Snapshot { view, battle, .. }) => {
                if battle.is_some() {
                    battle_seen = true;
                }
                views.push(view);
            }
            Some(_) => {}
            None => break, // inbox drained
        }
    }
    w.views = views.clone();
    w.last_view = views.last().cloned();
    w.last_battle_seen = battle_seen;
}

/// M11-T1: the same drained turn-end for the second party, so a pair of
/// EndTurns rolls the day while both snapshots stay capturable.
#[when("player 2 ends their turn")]
async fn ends_turn_2_wire(w: &mut WSWorld) {
    let party = party_of(2, &w.creator, &w.joiner);
    party.send(&Payload::EndTurn).await;
    let mut views = vec![];
    for _ in 0..5 {
        match party.recv(Duration::from_secs(2)).await {
            Some(Payload::Snapshot { view, .. }) => views.push(view),
            Some(_) => {}
            None => break, // inbox drained
        }
    }
    w.views = views.clone();
    w.last_view = views.last().cloned();
}

#[then(regex = r#"the snapshot lists player (\d+)'s queue as "([^"]*)""#)]
async fn queue_lists_wire(w: &mut WSWorld, player: u8, expected: String) {
    let v = w.last_view.as_ref().unwrap();
    let got = v
        .towns
        .iter()
        .find(|t| t.owner == player)
        .unwrap()
        .queued
        .clone()
        .unwrap_or_default();
    assert_eq!(got, expected, "town build queue over the wire");
}

#[then(regex = r#"player (\d+)'s hero has moved off \((\d+),(\d+)\)"#)]
async fn hero_moved_off(w: &mut WSWorld, player: u8, x: u8, y: u8) {
    let v = w
        .last_view
        .as_ref()
        .expect("no snapshot after the end of the turn");
    let hero = v
        .players
        .iter()
        .find(|p| p.id == player)
        .expect("player in view")
        .hero
        .as_ref();
    // Fog withholds an out-of-sight hero (M13-T3), and the bot's own seat has
    // no client in a bot match: absence means it is not standing there.
    if let Some(hero) = hero {
        assert!(
            !(hero.pos.x == x && hero.pos.y == y),
            "hero still standing at ({x},{y})"
        );
    }
}

#[then("the snapshot carries no running battle")]
async fn no_running_battle(w: &mut WSWorld) {
    assert!(
        !w.last_battle_seen,
        "a battle was attached to a snapshot after the end of the turn"
    );
}

#[when("another client tries to join")]
async fn another_joins(w: &mut WSWorld) {
    let joiner = connect_party(w).await;
    joiner
        .send(&Payload::Join {
            match_id: w.match_id.clone().expect("a match to join"),
        })
        .await;
    w.last_join_error = matches!(
        joiner.recv(Duration::from_secs(2)).await,
        Some(Payload::Error { .. })
    );
}

#[then("the join is rejected")]
async fn join_rejected(w: &mut WSWorld) {
    assert!(
        w.last_join_error,
        "the bot's seat was handed to a live client"
    );
}

// --- T43 endings over the wire ---

#[when(regex = r#"another client tries to join the match "([^"]+?)""#)]
async fn joins_named_match(w: &mut WSWorld, match_id: String) {
    let joiner = connect_party(w).await;
    joiner.send(&Payload::Join { match_id }).await;
    // The transport must ANSWER the rejection; silence is a failure, not a pass.
    w.last_join_error = matches!(
        joiner.recv(Duration::from_secs(2)).await,
        Some(Payload::Error { .. })
    );
}

/// A battle action sent where no battle runs: the error is the expectation.
#[when(regex = r#"player (\d+) attempts a battle (\w+)"#)]
async fn attempts_battle_action(w: &mut WSWorld, player: u8, action: String) {
    let party = party_of(player, &w.creator, &w.joiner);
    let payload = match action.as_str() {
        "move" => Payload::BattleMove {
            dest: rustlands_core::battle::Hex { col: 2, row: 4 },
        },
        other => panic!("unlisted battle attempt {other}"),
    };
    party.send(&payload).await;
    w.last_error = None;
    for _ in 0..4 {
        match party.recv(Duration::from_secs(2)).await {
            Some(Payload::Error { reason, .. }) => {
                w.last_error = Some(reason);
                return;
            }
            Some(_) => {}
            None => break,
        }
    }
}

#[then(regex = r#"the action is rejected with "([^"]+?)""#)]
async fn action_rejected_with(w: &mut WSWorld, want: String) {
    let got = w
        .last_error
        .as_ref()
        .expect("no error answered the action")
        .clone();
    assert_eq!(got, want, "the transport answered something else");
}

#[then(regex = r#"the game is over with player (\d+) the winner"#)]
async fn wire_game_over(w: &mut WSWorld, player: u8) {
    let v = w
        .last_view
        .as_ref()
        .expect("the match never sent its final snapshot");
    assert_eq!(
        v.winner,
        Some(player),
        "the match ended with the wrong winner"
    );
}

#[when("further actions are attempted after the game ended")]
async fn act_after_game_over(w: &mut WSWorld) {
    let party = party_of(1, &w.creator, &w.joiner);
    party.send(&Payload::EndTurn).await;
    w.last_error = None;
    for _ in 0..3 {
        match party.recv(Duration::from_secs(2)).await {
            Some(Payload::Error { reason, .. }) => {
                w.last_error = Some(reason);
                return;
            }
            Some(_) => {}
            None => break,
        }
    }
}

#[when("the first player disconnects")]
async fn first_player_disconnects(w: &mut WSWorld) {
    // Dropping the party closes the socket; the server removes its
    // connection and the sweeper keeps serving player 2.
    w.creator = None;
}

#[then("the remaining player receives the sweeper's turn advance")]
async fn sweeper_serves_survivor(w: &mut WSWorld) {
    let joiner = w.joiner.as_mut().expect("player 2 still connected");
    let deadline = tokio::time::Instant::now() + Duration::from_secs(6);
    // One-second turns: several sweeps must happen in the window, so the
    // advance to player 2 cannot be a queued pre-disconnect snapshot.
    let mut seen_other_turn = false;
    let mut seen_p2 = false;
    loop {
        match tokio::time::timeout_at(deadline, joiner.recv(Duration::from_secs(2))).await {
            Ok(Some(Payload::Snapshot { view, .. })) => {
                if view.current_player == 2 {
                    seen_p2 = true;
                } else {
                    seen_other_turn = true;
                }
                if seen_p2 && seen_other_turn {
                    return; // the sweeper handed the turn over and kept cycling
                }
            }
            Ok(Some(_)) => continue,
            Ok(None) | Err(_) => {
                panic!(
                    "no sweeper snapshot reached the surviving player (p2={seen_p2}, other={seen_other_turn})"
                );
            }
        }
    }
}

/// battle-actions-over-wire.feature: one action, one drained inbox; the LAST
/// snapshot is the post-action state (the transport broadcasts after the
/// auto-played side), battle attached or settled.
#[when(regex = r#"player (\d+) battle-moves to \((\d+),(\d+)\)"#)]
async fn battle_move_wire(w: &mut WSWorld, player: u8, col: u8, row: u8) {
    w.last_acting = w.battle_view.as_ref().and_then(|bv| bv.acting.clone());
    let party = party_of(player, &w.creator, &w.joiner);
    party
        .send(&Payload::BattleMove {
            dest: rustlands_core::battle::Hex { col, row },
        })
        .await;
    drain_battle_snapshots(w, player).await;
}

#[when(regex = r#"player (\d+) battle-shoots at \((\d+),(\d+)\)"#)]
async fn battle_shoot_wire(w: &mut WSWorld, player: u8, col: u8, row: u8) {
    let party = party_of(player, &w.creator, &w.joiner);
    party
        .send(&Payload::BattleShoot {
            target: rustlands_core::battle::Hex { col, row },
        })
        .await;
    drain_battle_snapshots(w, player).await;
}

#[when(regex = r#"player (\d+) battle-strikes at \((\d+),(\d+)\)"#)]
async fn battle_strike_wire(w: &mut WSWorld, player: u8, col: u8, row: u8) {
    let party = party_of(player, &w.creator, &w.joiner);
    party
        .send(&Payload::BattleStrike {
            target: rustlands_core::battle::Hex { col, row },
        })
        .await;
    drain_battle_snapshots(w, player).await;
}

#[when("player 1 battle-waits")]
async fn battle_wait_wire(w: &mut WSWorld) {
    party_of(1, &w.creator, &w.joiner)
        .send(&Payload::BattleWait)
        .await;
    drain_battle_snapshots(w, 1).await;
}

#[when("player 1 battle-defends")]
async fn battle_defend_wire(w: &mut WSWorld) {
    w.last_acting = w.battle_view.as_ref().and_then(|bv| bv.acting.clone());
    party_of(1, &w.creator, &w.joiner)
        .send(&Payload::BattleDefend)
        .await;
    drain_battle_snapshots(w, 1).await;
}

#[when(regex = r#"player (\d+) casts (\w+) at \((\d+),(\d+)\)"#)]
async fn battle_spell_wire(w: &mut WSWorld, player: u8, spell: String, col: u8, row: u8) {
    party_of(player, &w.creator, &w.joiner)
        .send(&Payload::BattleSpell {
            spell,
            target: rustlands_core::battle::Hex { col, row },
        })
        .await;
    drain_battle_snapshots(w, player).await;
}

/// A cast expected to be REFUSED: an error reply carries no snapshot, so this
/// step captures the reason instead of draining views.
#[when(regex = r#"player (\d+) tries to cast (\w+) at \((\d+),(\d+)\)"#)]
async fn battle_spell_refused(w: &mut WSWorld, player: u8, spell: String, col: u8, row: u8) {
    let party = party_of(player, &w.creator, &w.joiner);
    party
        .send(&Payload::BattleSpell {
            spell,
            target: rustlands_core::battle::Hex { col, row },
        })
        .await;
    w.last_error = None;
    for _ in 0..4 {
        match party.recv(Duration::from_secs(2)).await {
            Some(Payload::Error { reason, .. }) => {
                w.last_error = Some(reason);
                return;
            }
            Some(_) => {}
            None => break,
        }
    }
}

#[then(regex = r#"the battle view shows the hero's mana as (\d+) of (\d+)"#)]
async fn battle_mana_view(w: &mut WSWorld, mana: u16, mana_max: u16) {
    let bv = w.battle_view.as_ref().expect("no battle view captured");
    assert_eq!(
        (bv.your_mana, bv.your_mana_max),
        (mana, mana_max),
        "the spell points on the view differ"
    );
}

#[then(regex = r#"the battle view shows (\d+) attack bonus on the ([a-z]+)"#)]
async fn battle_atk_bonus_view(w: &mut WSWorld, bonus: i32, kind: String) {
    let bv = w.battle_view.as_ref().expect("no battle view captured");
    let s = bv
        .stacks
        .iter()
        .find(|s| s.kind == kind && s.count > 0)
        .unwrap_or_else(|| panic!("no live {kind} stack on the view"));
    assert_eq!(s.atk_bonus, bonus, "{kind} attack bonus on the view");
}

#[then(regex = r#"player (\d+)'s hero carries (\d+) mana"#)]
async fn hero_mana_wire(w: &mut WSWorld, player: u8, mana: u16) {
    let v = w.last_view.as_ref().expect("no snapshot captured");
    let hero = v
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.hero.as_ref())
        .expect("the player has no hero");
    assert_eq!(hero.mana, mana, "the hero's spell points after the battle");
}

// --- M17-T1: primary stats on the wire ---

#[then(regex = r#"player (\d+)'s hero has no pending level-up on the wire"#)]
async fn hero_no_offer_wire(w: &mut WSWorld, player: u8) {
    let v = w.last_view.as_ref().expect("no snapshot captured");
    let hero = v
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.hero.as_ref())
        .expect("the player has no hero");
    assert!(
        hero.pending.is_empty(),
        "player {player} arrived with a level-up already waiting"
    );
}

/// M17-T2: a pick with nothing waiting is REFUSED - an error reply carries no
/// snapshot, so this step captures the reason instead of draining views.
#[when(regex = r#"player (\d+) picks level-up option (\d+)"#)]
async fn wire_pick_levelup(w: &mut WSWorld, player: u8, pick: u8) {
    let party = party_of(player, &w.creator, &w.joiner);
    party.send(&Payload::LevelUp { pick }).await;
    w.last_error = None;
    for _ in 0..4 {
        match party.recv(Duration::from_secs(2)).await {
            Some(Payload::Error { reason, .. }) => {
                w.last_error = Some(reason);
                return;
            }
            Some(_) => {}
            None => break,
        }
    }
}

#[then(
    regex = r#"player (\d+)'s hero stands on (\d+) attack, (\d+) defense, (\d+) power and (\d+) knowledge"#
)]
async fn hero_stats_wire(w: &mut WSWorld, player: u8, atk: u8, def: u8, power: u8, knowledge: u8) {
    let v = w.last_view.as_ref().expect("no snapshot captured");
    let hero = v
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.hero.as_ref())
        .expect("the player has no hero");
    assert_eq!(
        (hero.attack, hero.defense, hero.power, hero.knowledge),
        (atk, def, power, knowledge),
        "the hero's primary stats on the snapshot"
    );
}

#[then(regex = r#"player (\d+)'s hero has a spell-point cap of (\d+)"#)]
async fn hero_mana_cap_wire(w: &mut WSWorld, player: u8, cap: u16) {
    let v = w.last_view.as_ref().expect("no snapshot captured");
    let hero = v
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.hero.as_ref())
        .expect("the player has no hero");
    assert_eq!(hero.mana_max, cap, "the hero's spell-point cap");
}

/// M17-T3: skills ride the owner's snapshot; a fresh hero carries none. The
/// skill itself cannot be SEEDED through the wire (like T2's offer), so this
/// pins the payload shape and the core suite owns the rule.
#[then(regex = r#"player (\d+)'s hero carries no skills on the wire"#)]
async fn hero_no_skills_wire(w: &mut WSWorld, player: u8) {
    let v = w.last_view.as_ref().expect("no snapshot captured");
    let hero = v
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.hero.as_ref())
        .expect("the player has no hero");
    assert!(
        hero.skills.is_empty(),
        "player {player} arrived with skills already learned: {:?}",
        hero.skills
    );
}

/// M18-T1: the artefacts this seat has seen ride the snapshot.
#[then(regex = r"the snapshot carries an artefact on \((\d+),(\d+)\)")]
async fn wire_artifact_on(w: &mut WSWorld, x: u8, y: u8) {
    let v = w.last_view.as_ref().expect("no snapshot captured");
    assert!(
        v.artifacts.iter().any(|a| a.pos.x == x && a.pos.y == y),
        "no artefact on ({x},{y}) on the snapshot: {:?}",
        v.artifacts
    );
}

/// M18-T1: a fresh hero's bag is empty (the payload shape the panel reads).
#[then(regex = r"player (\d+)'s hero carries no artefacts on the wire")]
async fn hero_no_artifacts_wire(w: &mut WSWorld, player: u8) {
    let v = w.last_view.as_ref().expect("no snapshot captured");
    let hero = v
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.hero.as_ref())
        .expect("the player has no hero");
    assert!(
        hero.artifacts.is_empty(),
        "player {player} arrived carrying {:?}",
        hero.artifacts
    );
}

/// M19-T1: the hero's book rides the owner's snapshot.
#[then(regex = r#"player (\d+)'s hero carries the spells "([^"]+?)" on the wire"#)]
async fn hero_book_wire(w: &mut WSWorld, player: u8, list: String) {
    let v = w.last_view.as_ref().expect("no snapshot captured");
    let hero = v
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.hero.as_ref())
        .expect("the player has no hero");
    let names: Vec<String> = hero
        .spells
        .iter()
        .map(|k| rustlands_core::game::spell_spec(*k).name.to_string())
        .collect();
    let expected: Vec<&str> = list.split(", ").collect();
    assert_eq!(names, expected, "player {player}'s book on the wire");
}

/// M19-T1: the battle payload serves the book with each spell's price and aim.
#[then(regex = r#"the battle view lists the spell "([a-z_]+)" priced (\d+) aimed at ([a-zA-Z]+)"#)]
async fn battle_book_wire(w: &mut WSWorld, name: String, cost: u16, target: String) {
    let bv = w.battle_view.as_ref().expect("no battle view captured");
    let s = bv
        .your_spells
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("{name} is not on the served book: {:?}", bv.your_spells));
    assert_eq!(s.cost, cost, "{name}'s price on the view");
    assert_eq!(
        format!("{:?}", s.target).to_lowercase(),
        target.to_lowercase()
    );
}

async fn drain_battle_snapshots(w: &mut WSWorld, player: u8) {
    let party = party_of(player, &w.creator, &w.joiner);
    let mut views = vec![];
    let mut last_battle_seen = false;
    for _ in 0..5 {
        match party.recv(Duration::from_secs(2)).await {
            Some(Payload::Snapshot { view, battle, .. }) => {
                views.push(view);
                last_battle_seen = battle.is_some();
                if let Some(bv) = battle {
                    w.battle_view = Some(bv);
                }
            }
            Some(Payload::Error { reason, .. }) => panic!("battle action rejected: {reason}"),
            Some(_) => {}
            None => break, // inbox drained
        }
    }
    // The deadline is a bound, never evidence: every action MUST be answered.
    assert!(
        !views.is_empty(),
        "no snapshot responded to the battle action in time"
    );
    w.views = views.clone();
    w.last_view = views.last().cloned();
    w.last_battle_seen = last_battle_seen;
}

#[then(regex = r#"the stack that acted stands at \((\d+),(\d+)\)"#)]
async fn acted_stack_stands(w: &mut WSWorld, col: u8, row: u8) {
    let bv = w.battle_view.as_ref().expect("no battle view captured");
    let kind = w.last_acting.clone().expect("a known acting front");
    assert!(
        bv.stacks
            .iter()
            .any(|s| s.count > 0 && s.kind == *kind && s.pos.col == col && s.pos.row == row),
        "the {kind} stack is not live at ({col},{row})"
    );
}

#[then("the stack that acted carries the defend flag")]
async fn acted_stack_defends(w: &mut WSWorld) {
    let bv = w.battle_view.as_ref().expect("no battle view captured");
    let kind = w.last_acting.clone().expect("a known acting front");
    assert!(
        bv.stacks.iter().any(|s| s.kind == *kind && s.defending),
        "the {kind} stack does not carry the defend flag"
    );
}

#[then(regex = r#"the acting stack is "([^"]+?)""#)]
async fn acting_is(w: &mut WSWorld, expected: String) {
    let bv = w.battle_view.as_ref().expect("no battle view captured");
    assert_eq!(
        bv.acting.as_deref(),
        Some(expected.as_str()),
        "the acting stack does not match"
    );
}

#[then(regex = r#"the battle shows round (\d+)"#)]
async fn battle_round(w: &mut WSWorld, round: u32) {
    let bv = w.battle_view.as_ref().expect("no battle view captured");
    assert_eq!(bv.round, round, "unexpected battle round");
}

#[then(regex = r#"the battle view shows "(\d+) ([^"]+?)" standing at \((\d+),(\d+)\)"#)]
async fn stack_stands(w: &mut WSWorld, count: u16, kind: String, col: u8, row: u8) {
    let bv = w.battle_view.as_ref().expect("no battle view captured");
    assert!(
        bv.stacks
            .iter()
            .any(|s| s.count == count && s.kind == kind && s.pos.col == col && s.pos.row == row),
        "{count} {kind} not at ({col},{row})"
    );
}

#[then(regex = r#"the ([^"]+?) at \((\d+),(\d+)\) are on (\d+) hp"#)]
async fn stack_hp(w: &mut WSWorld, kind: String, col: u8, row: u8, hp: u64) {
    let bv = w.battle_view.as_ref().expect("no battle view captured");
    let got = bv
        .stacks
        .iter()
        .find(|s| s.kind == kind && s.pos.col == col && s.pos.row == row)
        .map(|s| s.hp)
        .expect("stack present");
    assert_eq!(got, hp, "the {kind} stacks hit points are not pinned");
}

#[then(regex = r#"player (\d+)'s hero is on (\d+) XP"#)]
async fn hero_xp_wire(w: &mut WSWorld, player: u8, xp: u64) {
    let v = w.last_view.as_ref().expect("no snapshot after the battle");
    let xp_seen = v
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.hero.as_ref())
        .map(|h| h.xp)
        .expect("hero alive");
    assert_eq!(
        xp_seen, xp,
        "the hero's battle XP did not land over the wire"
    );
}

// --- M13-T3 fog of war over the wire ---

#[then("the view's seen bitmap covers the map")]
async fn seen_covers_map(w: &mut WSWorld) {
    let v = w.last_view.as_ref().expect("no snapshot to check fog on");
    let seen = v
        .seen
        .as_ref()
        .expect("the snapshot carries its seen bitmap");
    assert_eq!(
        seen.len(),
        v.map_w as usize * v.map_h as usize,
        "one fog mark per tile"
    );
    assert!(
        seen.chars().all(|c| c == '0' || c == '1'),
        "seen marks are '0' or '1'"
    );
}

/// M20-T2: a chest question on the owner's snapshot.
#[then(regex = r"^the snapshot offers player (\d+) a chest of (\d+) scrap or (\d+) xp$")]
async fn chest_offer_wire(w: &mut WSWorld, player: u8, scrap: u16, xp: u64) {
    let v = w.last_view.as_ref().expect("no snapshot captured");
    assert_eq!(v.you, player, "the snapshot belongs to another seat");
    let offer = v
        .chest_offer
        .as_ref()
        .unwrap_or_else(|| panic!("no chest offer for player {player}"));
    assert_eq!((offer.scrap, offer.xp), (scrap, xp), "the chest's rewards");
}

#[then("the snapshot offers no chest")]
async fn no_chest_offer_wire(w: &mut WSWorld) {
    let v = w.last_view.as_ref().expect("no snapshot captured");
    assert!(v.chest_offer.is_none(), "a chest is still waiting");
}

/// M20-T2: the pick over the socket.
#[when(regex = r"^player (\d+) picks the chest's option (\d+)$")]
async fn chest_pick_wire(w: &mut WSWorld, player: u8, pick: u8) {
    let party = party_of(player, &w.creator, &w.joiner);
    party.send(&Payload::Chest { pick }).await;
    let mut views = vec![];
    for _ in 0..5 {
        match party.recv(Duration::from_secs(2)).await {
            Some(Payload::Snapshot { view, .. }) => views.push(view),
            Some(_) => {}
            None => break,
        }
    }
    w.last_view = views.last().cloned();
}

/// M20-T1: a mine on the snapshot — unowned until somebody walks onto it.
#[then(regex = r"^the snapshot lists the mine at \((\d+),(\d+)\) as (player \d+|unowned)$")]
async fn mine_wire(w: &mut WSWorld, x: u8, y: u8, who: String) {
    let v = w.last_view.as_ref().expect("no snapshot captured");
    let mine = v
        .mines
        .iter()
        .find(|m| m.pos.x == x && m.pos.y == y)
        .unwrap_or_else(|| panic!("no mine at ({x},{y}): {:?}", v.mines));
    let want = if who == "unowned" {
        None
    } else {
        Some(who.replace("player ", "").parse::<u8>().unwrap())
    };
    assert_eq!(mine.owner, want, "the mine at ({x},{y}) on the wire");
}

/// M19-T4: a map spell over the socket — the payload carries the aim.
#[when(regex = r"player (\d+) casts ([a-z_]+) on the map at \((\d+),(\d+)\)$")]
async fn adventure_cast_wire(w: &mut WSWorld, player: u8, spell: String, x: u8, y: u8) {
    let party = party_of(player, &w.creator, &w.joiner);
    party
        .send(&Payload::Adventure {
            spell,
            target: Some(Pos { x, y }),
        })
        .await;
    let mut views = vec![];
    for _ in 0..5 {
        match party.recv(Duration::from_secs(2)).await {
            Some(Payload::Snapshot { view, .. }) => views.push(view),
            Some(_) => {}
            None => break,
        }
    }
    w.last_view = views.last().cloned();
}

#[then(regex = r"the snapshot marks \((\d+),(\d+)\) seen$")]
async fn snapshot_marks_seen(w: &mut WSWorld, x: u8, y: u8) {
    let v = w.last_view.as_ref().expect("no snapshot to check fog on");
    let mark = v
        .seen
        .as_ref()
        .and_then(|s| s.chars().nth(x as usize * v.map_w as usize + y as usize));
    assert_eq!(mark, Some('1'), "tile ({x},{y}) must be seen");
}

#[then("the seen bitmap marks player 1's hero tile")]
async fn seen_marks_hero(w: &mut WSWorld) {
    let v = w.last_view.as_ref().expect("no snapshot to check fog on");
    let hero = v
        .players
        .iter()
        .find(|p| p.id == 1)
        .and_then(|p| p.hero.as_ref())
        .expect("player 1's hero");
    let mark = v.seen.as_ref().and_then(|s| {
        s.chars()
            .nth(hero.pos.x as usize * v.map_w as usize + hero.pos.y as usize)
    });
    assert_eq!(mark, Some('1'), "the hero's own tile must be seen");
}

#[then(regex = r"the view sends the neutral stack on \((\d+),(\d+)\)")]
async fn view_sends_neutral(w: &mut WSWorld, x: u8, y: u8) {
    let v = w
        .last_view
        .as_ref()
        .expect("no snapshot to check neutrals on");
    assert!(
        v.neutrals.iter().any(|n| n.pos.x == x && n.pos.y == y),
        "the in-sight neutral at ({x},{y}) is missing: {:?}",
        v.neutrals
    );
}

#[then("no neutral outside player 1's sight rides the view")]
async fn neutrals_respect_fog(w: &mut WSWorld) {
    let v = w
        .last_view
        .as_ref()
        .expect("no snapshot to check neutrals on");
    let hero = v
        .players
        .iter()
        .find(|p| p.id == 1)
        .and_then(|p| p.hero.as_ref())
        .expect("player 1's hero");
    for n in &v.neutrals {
        let dx = n.pos.x.abs_diff(hero.pos.x);
        let dy = n.pos.y.abs_diff(hero.pos.y);
        assert!(
            dx.max(dy) <= rustlands_core::game::HERO_SIGHT,
            "neutral at ({},{}) rides the payload {} tiles from the hero",
            n.pos.x,
            n.pos.y,
            dx.max(dy)
        );
    }
}

#[tokio::main]
async fn main() {
    WSWorld::cucumber()
        .fail_on_skipped()
        .run_and_exit(concat!(env!("CARGO_MANIFEST_DIR"), "/features"))
        .await;
}
