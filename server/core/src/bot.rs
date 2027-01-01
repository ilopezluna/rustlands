//! Deterministic rule-based player on the adventure map (M4, issue #24).
//!
//! The ladder below is the whole bot: same state in, same intents out.
//! Encounters stay pending in the core — the transport settles them.

use crate::battle::Battle;
use crate::game::{Event, Intent, Match, Pos, Unit};

/// M23-T1: the ladder the bot climbs in its own town, in one place. One rung a
/// turn — `Match::build` refuses a busy queue, and a town that grows slowly is
/// easier to read in a replay than one that jumps.
/// M26-T3: the bot trades when a resource runs rich while another runs dry.
const TRADE_NEED: u16 = 400;
const TRADE_LOW: u16 = 100;
const TRADE_CHUNK: u16 = 50;

const BUILD_ORDER: [&str; 7] = [
    "barracks",
    "archery_range",
    "kennel",
    "fort",
    "town_hall",
    "mage_guild",
    "forge",
];

/// Runs the bot's full turn: act on the ladder until nothing is worth doing,
/// build and recruit on the own town, then hand the turn over.
pub fn play_turn(m: &mut Match, player: u8) -> Vec<Event> {
    if m.current_player() != player {
        // Hard no-op guard: the transport owns the turn order; the bot also
        // applies EndTurn below, so acting outside its seat would steal turns.
        return vec![];
    }
    // M15-T3: a hero-less bot buys one back from its town instead of idling;
    // a seat with no town has nothing to hire from and just ends the turn.
    let mut events = if bot_hero(m, player).is_none() {
        m.hire_hero(player).unwrap_or_default()
    } else {
        vec![]
    };
    // M23-T1: the town half of the game comes FIRST: a bot that walks out and
    // builds on the way back would never build at all.
    if stands_on_own_town(m, player) {
        // M23-T1: the town half of the game. `build` owns the rules — the bot
        // only names the rung and lets the gate say no.
        for building in BUILD_ORDER {
            let built = m
                .towns
                .iter()
                .find(|t| t.owner == player)
                .map(|t| t.buildings.contains(&building) || t.build_queue.is_some())
                .unwrap_or(true);
            if built {
                continue;
            }
            if m.build(player, building).is_ok() {
                break;
            }
        }
    }
    // M23-T3: someone marching on the town pulls the hero home before any
    // greedy detour — a town is worth more than a pile.
    if let Some(pos) = threat_home(m, player) {
        let hero = bot_hero(m, player).filter(|(_, p, _)| *p != pos);
        if let Some((name, _, _)) = hero {
            if let Ok(mut evs) = m.apply(Intent::Move {
                hero: name,
                dest: pos,
            }) {
                events.append(&mut evs);
            }
        }
    }
    // M23-T3: with an enemy hero closing in, the hero holds its ground (and the
    // town spends its scrap) instead of chasing a pile out of the gates.
    let holding = threat_near(m, player);
    while let Some(intent) = next_intent(m, player) {
        if holding {
            break;
        }
        match m.apply(intent) {
            Ok(mut evs) => {
                // An engagement ends the march: the encounter is the turn's climax.
                let engaged = evs
                    .iter()
                    .any(|e| matches!(e, Event::EncounterPending { .. }));
                events.append(&mut evs);
                if engaged {
                    break;
                }
            }
            Err(_) => break, // unreachable by construction; refuse to loop on it
        }
    }
    if stands_on_own_town(m, player) {
        // M16-T3: the ladder M16-T1 completed, cheapest first; the recruit call
        // checks the price, the dwelling and the pool.
        // M23-T2: buy what the ARMY is thinnest in, not the cheapest rung. An
        // empty army falls back to the highest tier it can sell (the tie-break
        // is the tier's own level), so a fresh hero buys up, and a hero with a
        // column of riflemen buys the archers it has none of.
        // M24-T3: the bot never even tries the other faction's kinds.
        let faction = m
            .towns
            .iter()
            .find(|t| t.owner == player)
            .map(|t| t.faction)
            .unwrap_or_default();
        let mut order: Vec<&'static str> = crate::game::unit_kinds()
            .iter()
            .copied()
            .filter(|kind| crate::game::faction_of_kind(kind) == Some(faction))
            .collect();
        let thinness = |kind: &str| -> u32 {
            m.players
                .iter()
                .filter(|p| p.id == player)
                .filter_map(|p| p.hero.as_ref())
                .map(|h| {
                    h.army
                        .iter()
                        .filter(|s| s.unit.kind == kind)
                        .map(|s| u32::from(s.count))
                        .sum::<u32>()
                })
                .next()
                .unwrap_or(0)
        };
        // Tie-break on the ladder's own order, so an army with nothing in it
        // buys the lowest rung it can sell and the choice stays readable.
        order.sort_by_key(|kind| (thinness(kind), *kind));
        for kind in order {
            if m.recruit(player, kind, 1).is_ok() {
                break;
            }
        }
        // M21-T3: with a forge up, spend what is left on the upgrades — highest
        // tier first, in a fixed order, so the scrap goes where it fights.
        for kind in [
            "ghouls",
            "wolves",
            "scavengers",
            "archers",
            "raiders",
            "riflemen",
        ] {
            // One creature at a time: the action merges into the stack, and a
            // per-creature call keeps the bot's spend proportional to its stock.
            while let Ok(mut evs) = m.upgrade(player, kind, 1) {
                events.append(&mut evs);
            }
        }
    }
    // M26-T3: with a market up, convert what it cannot spend into what it needs
    // — a bot flooded with components and starved of cells simply stops building.
    let has_market = m
        .towns
        .iter()
        .find(|t| t.owner == player)
        .is_some_and(|t| t.buildings.contains(&"marketplace"));
    if has_market {
        let stock = |m: &Match, r: crate::game::Resource| {
            m.players
                .iter()
                .find(|p| p.id == player)
                .map(|p| p.stock(r))
                .unwrap_or(0)
        };
        let kinds = [
            crate::game::Resource::Scrap,
            crate::game::Resource::Cells,
            crate::game::Resource::Components,
        ];
        for give in kinds {
            for take in kinds {
                if give == take {
                    continue;
                }
                let mut guard = 0;
                while stock(m, give) >= TRADE_NEED && stock(m, take) < TRADE_LOW && guard < 20 {
                    guard += 1;
                    match m.apply(Intent::Trade {
                        give,
                        take,
                        amount: TRADE_CHUNK,
                    }) {
                        Ok(mut evs) => events.append(&mut evs),
                        Err(_) => break,
                    }
                }
            }
        }
    }
    events.extend(m.apply(Intent::EndTurn).unwrap_or_default());
    events
}

/// Picks the next move: the nearest reachable pile first, else the nearest
/// winnable encounter (neutral stack or enemy hero). `None` when the ladder
/// has nothing left for this turn.
fn next_intent(m: &Match, player: u8) -> Option<Intent> {
    // M17-T2: a pending level-up comes before any move - the ladder would
    // otherwise leave the offer unanswered until the turn's end auto-pick.
    // Policy: attack if it is on the table, else the first option.
    if let Some(offer) = m
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.hero.as_ref())
        .and_then(|h| h.pending.first())
    {
        let attack = crate::game::Offer::Stat {
            stat: crate::game::Stat::Attack,
        };
        let pick = if offer.options[0] == attack {
            0
        } else if offer.options[1] == attack {
            1
        } else {
            0
        };
        return Some(Intent::ChooseLevelUp { pick });
    }
    let (name, from, mp) = bot_hero(m, player)?;
    let pathfinding = m
        .hero(&name)
        .skill_rank(crate::game::SkillKind::Pathfinding);
    let cost_of = |p: Pos| m.step_cost(p, pathfinding);
    let blocked = blocked_for(m, player, from);

    let mut candidates: Vec<((usize, u8, u8), Pos)> = vec![];
    for pile in &m.piles {
        if pile.pos == from {
            continue; // moving onto the own tile would pick nothing and loop forever
        }
        // A pile that landed on an enemy town stays out of the bot's ladder:
        // attacking a town is a siege the bot does not pick yet (M15-T1 makes
        // it legal, this slice keeps the bot's policy unchanged).
        if m.towns
            .iter()
            .any(|t| t.owner != player && t.pos == pile.pos)
        {
            continue;
        }
        let Some((cost, path)) = crate::game::shortest_path(from, pile.pos, &blocked, &cost_of)
        else {
            continue;
        };
        if cost > mp as u32 || !route_is_clean(m, player, &path) {
            continue;
        }
        candidates.push(((cost as usize, pile.pos.x, pile.pos.y), pile.pos));
    }
    // M25-T3: a stone still holding XP for this seat is a pickup.
    for s in &m.stones {
        if s.pos == from || s.used.contains(&player) {
            continue;
        }
        let Some((cost, path)) = crate::game::shortest_path(from, s.pos, &blocked, &cost_of) else {
            continue;
        };
        if cost > mp as u32 || !route_is_clean(m, player, &path) {
            continue;
        }
        candidates.push(((cost as usize, s.pos.x, s.pos.y), s.pos));
    }
    if candidates.is_empty() {
        for n in &m.neutrals {
            let defender = [(n.count, n.unit)];
            if !wins_against(m, player, &defender) {
                continue;
            }
            let Some((cost, path)) = crate::game::shortest_path(from, n.pos, &blocked, &cost_of)
            else {
                continue;
            };
            if cost > mp as u32 || !route_is_clean(m, player, &path) {
                continue;
            }
            candidates.push(((cost as usize, n.pos.x, n.pos.y), n.pos));
        }
        for e in &m.players {
            let Some(defender) = e.hero.as_ref().filter(|h| h.owner != player) else {
                continue;
            };
            let stacks: Vec<(u16, Unit)> =
                defender.army.iter().map(|s| (s.count, s.unit)).collect();
            if !wins_against(m, player, &stacks) {
                continue;
            }
            let Some((cost, path)) =
                crate::game::shortest_path(from, defender.pos, &blocked, &cost_of)
            else {
                continue;
            };
            if cost > mp as u32 || !route_is_clean(m, player, &path) {
                continue;
            }
            candidates.push((
                (cost as usize, defender.pos.x, defender.pos.y),
                defender.pos,
            ));
        }
        // M25-T3: a guarded dwelling is a fight with a prize behind it.
        for d in &m.dwellings {
            if d.guards.is_empty() || d.flagged.is_some() {
                continue;
            }
            let stacks: Vec<(u16, Unit)> = d.guards.iter().map(|s| (s.count, s.unit)).collect();
            if !wins_against(m, player, &stacks) {
                continue;
            }
            let Some((cost, path)) = crate::game::shortest_path(from, d.pos, &blocked, &cost_of)
            else {
                continue;
            };
            if cost > mp as u32 || !route_is_clean(m, player, &path) {
                continue;
            }
            candidates.push(((cost as usize, d.pos.x, d.pos.y), d.pos));
        }
        // M16-T3: a town is the ladder's LAST resort — only when nothing else
        // was worth doing. An empty garrison always falls; a held one only when
        // the estimate fight is won.
    }
    if candidates.is_empty() {
        for t in &m.towns {
            if t.owner == player || t.pos == from {
                continue;
            }
            let garrison: Vec<(u16, Unit)> = t.garrison.iter().map(|s| (s.count, s.unit)).collect();
            if !garrison.is_empty() && !wins_against(m, player, &garrison) {
                continue;
            }
            let Some((cost, path)) = crate::game::shortest_path(from, t.pos, &blocked, &cost_of)
            else {
                continue;
            };
            if cost > mp as u32 || !route_is_clean(m, player, &path) {
                continue;
            }
            candidates.push(((cost as usize, t.pos.x, t.pos.y), t.pos));
        }
    }

    candidates
        .into_iter()
        .min_by_key(|(key, _)| *key)
        .map(|(_, dest)| Intent::Move { hero: name, dest })
}

/// Tiles the mover may not route through: the other hero and enemy towns
/// (mirrors the rules `apply` enforces, minus the walkable destination itself).
fn blocked_for(m: &Match, player: u8, from: Pos) -> Vec<Pos> {
    let mut blocked: Vec<Pos> = m
        .players
        .iter()
        .filter(|p| p.id != player)
        .filter_map(|p| p.hero.as_ref())
        .map(|h| h.pos)
        .collect();
    for t in &m.towns {
        if t.owner != player && t.pos != from {
            blocked.push(t.pos);
        }
    }
    blocked
}

/// An estimate fight runs the very engine the real battle would, so the
/// verdict is exact for this deterministic game.
fn wins_against(m: &Match, player: u8, defender: &[(u16, Unit)]) -> bool {
    let Some(attacker) = m
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.hero.as_ref())
        .map(|h| h.army.iter().map(|s| (s.count, s.unit)).collect::<Vec<_>>())
    else {
        return false;
    };
    if attacker.is_empty() || defender.is_empty() {
        return false;
    }
    let mut b = Battle::new(attacker, defender.to_vec());
    b.autoplay();
    b.winner == Some(0)
}

/// A route may not cross a stack the bot would never choose to fight.
fn route_is_clean(m: &Match, player: u8, path: &[Pos]) -> bool {
    path.iter().all(|step| {
        !m.neutrals
            .iter()
            .any(|n| n.pos == *step && !wins_against(m, player, &[(n.count, n.unit)]))
    })
}

fn bot_hero(m: &Match, player: u8) -> Option<(String, Pos, usize)> {
    m.players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.hero.as_ref())
        .map(|h| (h.name.clone(), h.pos, h.movement_points as usize))
}

/// M23-T3: the bot's own town, when an enemy hero stands within sniffing
/// distance of it. `None` when the coast is clear — or when the hero is already
/// home (there is nowhere to walk to).
fn threat_home(m: &Match, player: u8) -> Option<Pos> {
    let town = m.towns.iter().find(|t| t.owner == player)?.pos;
    let home = bot_hero(m, player).map(|(_, pos, _)| pos);
    if home == Some(town) || !threat_near(m, player) {
        return None;
    }
    Some(town)
}

/// Whether an enemy hero stands within `2 × HERO_SIGHT` of the bot's town.
fn threat_near(m: &Match, player: u8) -> bool {
    let Some(town) = m.towns.iter().find(|t| t.owner == player).map(|t| t.pos) else {
        return false;
    };
    m.players
        .iter()
        .filter(|p| p.id != player)
        .filter_map(|p| p.hero.as_ref())
        .any(|h| {
            let dx = i32::from(h.pos.x) - i32::from(town.x);
            let dy = i32::from(h.pos.y) - i32::from(town.y);
            dx.abs() + dy.abs() <= i32::from(2 * crate::game::HERO_SIGHT)
        })
}

fn stands_on_own_town(m: &Match, player: u8) -> bool {
    m.players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.hero.as_ref())
        .is_some_and(|h| m.towns.iter().any(|t| t.owner == player && t.pos == h.pos))
}
