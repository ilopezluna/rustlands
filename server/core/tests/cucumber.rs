use cucumber::{given, then, when, World};
use rustlands_core::game::{Event, Intent, Match, Pos, Resource};

#[derive(Debug, Default, World)]
pub struct GameWorld {
    pub game: Option<Match>,
    pub last: Option<Result<Vec<Event>, rustlands_core::game::Reject>>,
    pub last_build: Option<Result<(), rustlands_core::game::Reject>>,
    pub last_recruit: Option<Result<(), rustlands_core::game::Reject>>,
    /// M15-T3: the last hire, so a scenario can pin its reject.
    pub last_hire: Option<Result<Vec<rustlands_core::game::Event>, rustlands_core::game::Reject>>,
    pub last_transfer: Option<Result<(), rustlands_core::game::Reject>>,
    pub battle: Option<rustlands_core::battle::Battle>,
    /// M22-T3: the pool a wound left, so the drain scenario can compare.
    pub battle_wounded: Option<u64>,
    pub battle_last: Option<Result<(), rustlands_core::battle::BattleReject>>,
    pub last_view: Option<rustlands_core::game::MatchView>,
}

fn set_hero(w: &mut GameWorld, name: &str, x: u8, y: u8, mp: u16) {
    let hero = w.game.as_mut().unwrap().hero_mut(name);
    hero.pos = Pos { x, y };
    hero.movement_points = mp;
}

#[given(regex = r"a (\d+)x(\d+) square-tile map")]
async fn new_map(w: &mut GameWorld, width: u8, height: u8) {
    assert_eq!(
        (width, height),
        (rustlands_core::game::MAP_W, rustlands_core::game::MAP_H),
        "the feature declares the core's map dimensions"
    );
    w.game = Some(Match::new_two_players());
}

#[then(regex = r"the view reports a (\d+)x(\d+) map")]
async fn view_reports_map(w: &mut GameWorld, width: u8, height: u8) {
    let v = w.last_view.as_ref().expect("the view was built");
    assert_eq!((v.map_w, v.map_h), (width, height));
    let terrain = v.terrain.as_ref().expect("terrain in the view");
    assert_eq!(
        terrain.len(),
        width as usize * height as usize,
        "one mark per tile"
    );
}

#[when(regex = r"the wilds are seeded with (\d+)")]
async fn wilds_seeded(w: &mut GameWorld, seed: u64) {
    w.game.as_mut().unwrap().seed_wilds(seed);
}

#[then(regex = r"a match seeded with (\d+) has (?:the )?(same|different) terrain")]
async fn wilds_compared(w: &mut GameWorld, seed: u64, relation: String) {
    let mut other = Match::new_two_players();
    other.seed_wilds(seed);
    let equal = w.game.as_ref().unwrap().terrain == other.terrain;
    assert_eq!(equal, relation == "same", "seed {seed} vs the seeded match");
}

#[then(regex = r#""([^"]+?)" reaches \((\d+),(\d+)\) through the wilds"#)]
async fn reaches_through_wilds(w: &mut GameWorld, name: String, x: u8, y: u8) {
    let dest = Pos { x, y };
    let result = w.game.as_mut().unwrap().apply(Intent::Move {
        hero: name.clone(),
        dest,
    });
    assert!(result.is_ok(), "wilds blocked the corridor: {result:?}");
    assert_eq!(w.game.as_ref().unwrap().hero(&name).pos, dest);
}

#[given(
    regex = r#"hero "([^"]+?)" of player (\d+) at \((\d+),(\d+)\) with (\d+) movement points?"#
)]
async fn hero_at_player(w: &mut GameWorld, name: String, _player: u8, x: u8, y: u8, mp: u16) {
    set_hero(w, &name, x, y, mp);
}

#[given(regex = r#"hero "([^"]+?)" at \((\d+),(\d+)\) with (\d+) movement points?"#)]
async fn hero_at(w: &mut GameWorld, name: String, x: u8, y: u8, mp: u16) {
    set_hero(w, &name, x, y, mp);
}

#[when(regex = r#""([^"]+?)" (?:tries to )?moves? (?:onto|to) \((\d+),(\d+)\)"#)]
async fn move_to(w: &mut GameWorld, name: String, x: u8, y: u8) {
    let result = w.game.as_mut().unwrap().apply(Intent::Move {
        hero: name,
        dest: Pos { x, y },
    });
    w.last = Some(result);
}

#[then(regex = r#""([^"]+?)" walks \((\d+),(\d+)\) then \((\d+),(\d+)\)"#)]
async fn walked(w: &mut GameWorld, _name: String, x1: u8, y1: u8, x2: u8, y2: u8) {
    let events = w.last.as_ref().unwrap().as_ref().unwrap();
    let moved = events.iter().find_map(|e| match e {
        Event::HeroMoved { walked, .. } => Some(walked),
        _ => None,
    });
    assert_eq!(
        moved,
        Some(&vec![Pos { x: x1, y: y1 }, Pos { x: x2, y: y2 }])
    );
}

#[then(regex = r#""([^"]+?)" walks a single step to \((\d+),(\d+)\)"#)]
async fn walked_one(w: &mut GameWorld, _name: String, x: u8, y: u8) {
    let events = w.last.as_ref().unwrap().as_ref().unwrap();
    let moved = events.iter().find_map(|e| match e {
        Event::HeroMoved { walked, .. } => Some(walked),
        _ => None,
    });
    assert_eq!(moved, Some(&vec![Pos { x, y }]));
}

#[then(regex = r#""([^"]+?)" is (?:still )?at \((\d+),(\d+)\)"#)]
async fn is_at(w: &mut GameWorld, name: String, x: u8, y: u8) {
    let hero = w.game.as_ref().unwrap().hero(&name);
    assert_eq!((hero.pos.x, hero.pos.y), (x, y));
}

#[then(regex = r#""([^"]+?)" has (\d+) movement points? left"#)]
async fn mp_left(w: &mut GameWorld, name: String, mp: u16) {
    assert_eq!(w.game.as_ref().unwrap().hero(&name).movement_points, mp);
}

#[then("the move is rejected")]
async fn rejected(w: &mut GameWorld) {
    assert!(w.last.as_ref().unwrap().is_err());
}

#[given(regex = r#"player (\d+) has 0 of each resource"#)]
async fn player_starts_flat(w: &mut GameWorld, player: u8) {
    // Must be a real reset: live matches seed the stocks (500s/400c/100com).
    let p = w
        .game
        .as_mut()
        .unwrap()
        .players
        .iter_mut()
        .find(|p| p.id == player)
        .unwrap();
    p.scrap = 0;
    p.cells = 0;
    p.components = 0;
}

fn resource_word(word: &str) -> Resource {
    match word {
        "scrap" => Resource::Scrap,
        "cells" => Resource::Cells,
        _ => Resource::Components,
    }
}

#[given(regex = r#"an? (scrap|cells|components) pile of (\d+) on \((\d+),(\d+)\)"#)]
async fn add_pile(w: &mut GameWorld, word: String, amount: u16, x: u8, y: u8) {
    w.game
        .as_mut()
        .unwrap()
        .place_pile(resource_word(&word), amount, Pos { x, y });
}

#[then("the pile is gone")]
async fn one_pile_gone(w: &mut GameWorld) {
    assert!(w.game.as_ref().unwrap().piles.is_empty());
}

#[then("both piles are gone")]
async fn two_piles_gone(w: &mut GameWorld) {
    assert!(w.game.as_ref().unwrap().piles.is_empty());
}

#[then(regex = r#"player (\d+) stock for "(\w+)" is (\d+)"#)]
async fn stock(w: &mut GameWorld, player: u8, word: String, amount: u16) {
    let game = w.game.as_ref().unwrap();
    let p = game.players.iter().find(|p| p.id == player).unwrap();
    assert_eq!(p.stock(resource_word(&word)), amount);
}

#[given(regex = r#"hero "([^"]+?)" of player (\d+) with (\d+) riflemen"#)]
async fn hero_army(w: &mut GameWorld, name: String, player: u8, count: u16) {
    let game = w.game.as_mut().unwrap();
    let hero = game.hero_mut(&name);
    assert_eq!(hero.owner, player, "M1 heroes map 1:1 to their owner");
    hero.army = vec![rustlands_core::game::HeroStack {
        unit: rustlands_core::game::RIFLEMAN,
        count,
    }];
}

#[given(regex = r#"hero "([^"]+?)" of player (\d+) with army "([^"]+?)""#)]
async fn hero_army_mixed(w: &mut GameWorld, name: String, player: u8, army: String) {
    let game = w.game.as_mut().unwrap();
    let hero = game.hero_mut(&name);
    assert_eq!(hero.owner, player, "M1 heroes map 1:1 to their owner");
    hero.army = rustlands_core::battle::parse_army(&army)
        .into_iter()
        .map(|(count, unit)| rustlands_core::game::HeroStack { unit, count })
        .collect();
}

#[given(regex = r#"a neutral stack of (\d+) (raiders|archers|riflemen|wolves) on \((\d+),(\d+)\)"#)]
async fn add_neutral(w: &mut GameWorld, count: u16, kind: String, x: u8, y: u8) {
    let unit = rustlands_core::battle::unit_kind(&kind);
    w.game
        .as_mut()
        .unwrap()
        .place_neutral(unit, count, Pos { x, y });
}

#[then("combat resolves automatically")]
async fn combat_happened(w: &mut GameWorld) {
    let events = w.last.as_ref().unwrap().as_ref().unwrap();
    assert!(events
        .iter()
        .any(|e| matches!(e, Event::CombatResolved { .. })));
}

#[then(regex = r#""([^"]+?)" wins with at least one rifleman"#)]
async fn winner_survivors(w: &mut GameWorld, name: String) {
    let game = w.game.as_ref().unwrap();
    let hero = game.hero(&name);
    assert!(hero.army.iter().map(|s| s.count).sum::<u16>() >= 1);
}

#[then("the raider stack is gone")]
async fn raiders_gone(w: &mut GameWorld) {
    assert!(w.game.as_ref().unwrap().neutrals.is_empty());
}

#[then(regex = r#"player (\d+) loses the hero"#)]
async fn hero_lost(w: &mut GameWorld, player: u8) {
    let game = w.game.as_ref().unwrap();
    let p = game.players.iter().find(|p| p.id == player).unwrap();
    assert!(p.heroes.is_empty());
}

#[then(regex = r#"player (\d+) is eliminated"#)]
async fn eliminated(w: &mut GameWorld, player: u8) {
    let game = w.game.as_ref().unwrap();
    let p = game.players.iter().find(|p| p.id == player).unwrap();
    assert!(!p.alive);
}

#[then(regex = r#"player (\d+) is alive"#)]
async fn alive(w: &mut GameWorld, player: u8) {
    let game = w.game.as_ref().unwrap();
    let p = game.players.iter().find(|p| p.id == player).unwrap();
    assert!(p.alive, "player {player} was eliminated");
}

#[given(regex = r#"player (\d+) has no town"#)]
async fn no_town(w: &mut GameWorld, player: u8) {
    w.game.as_mut().unwrap().towns.retain(|t| t.owner != player);
}

#[when(regex = r#"player (\d+) (?:hires|tries to hire) a hero"#)]
async fn hire_hero(w: &mut GameWorld, player: u8) {
    let res = w.game.as_mut().unwrap().hire_hero(player);
    w.last_hire = Some(res);
}

#[then("the hire is rejected")]
async fn hire_rejected(w: &mut GameWorld) {
    assert!(
        w.last_hire.as_ref().expect("no hire attempted").is_err(),
        "the hire was accepted"
    );
}

#[given(regex = r#"it is player (\d+)'s turn"#)]
async fn current_turn(w: &mut GameWorld, player: u8) {
    // Advance turn order (no movement intents) until the named player is current.
    for _ in 0..w.game.as_ref().unwrap().players.len() {
        if w.game.as_ref().unwrap().current_player() == player {
            return;
        }
        w.game
            .as_mut()
            .unwrap()
            .apply(Intent::EndTurn)
            .expect("advancing to the target player must not fail");
    }
    panic!("player {player} can never become current");
}

#[given(regex = r#"player (\d+) is eliminated"#)]
async fn given_eliminated(w: &mut GameWorld, player: u8) {
    let p = w
        .game
        .as_mut()
        .unwrap()
        .players
        .iter_mut()
        .find(|p| p.id == player)
        .unwrap();
    p.alive = false;
    p.heroes.clear();
}

#[when(regex = r#"player (\d+) ends their turn"#)]
async fn end_turn(w: &mut GameWorld, player: u8) {
    let game = w.game.as_mut().unwrap();
    assert_eq!(
        game.current_player(),
        player,
        "only the current player's intents reach the core"
    );
    w.last = game.apply(Intent::EndTurn).into();
}

#[then(regex = r#"player (\d+) becomes the current player(?: again)?"#)]
async fn current_player_is(w: &mut GameWorld, player: u8) {
    assert_eq!(w.game.as_ref().unwrap().current_player(), player);
}

#[given("both heroes spent their movement points")]
async fn heroes_spent(w: &mut GameWorld) {
    for p in &mut w.game.as_mut().unwrap().players {
        if let Some(h) = p.first_hero_mut() {
            h.movement_points = 0;
        }
    }
}

#[then("every hero's movement points are reset")]
async fn mp_reset(w: &mut GameWorld) {
    for p in w.game.as_ref().unwrap().players.iter() {
        if let Some(h) = p.first_hero() {
            // The daily refill is the slowest stack's allowance (M13-T2).
            assert_eq!(
                h.movement_points,
                h.daily_allowance(),
                "{}'s refill",
                h.name
            );
        }
    }
}

#[then(regex = r#""([^"]+?)"'s daily allowance is (\d+)"#)]
async fn daily_allowance(w: &mut GameWorld, name: String, want: u16) {
    let game = w.game.as_ref().unwrap();
    assert_eq!(game.hero(&name).daily_allowance(), want);
}

#[given(regex = r#""([^"]+?)" has spent all their movement points"#)]
async fn spent_all(w: &mut GameWorld, name: String) {
    w.game.as_mut().unwrap().hero_mut(&name).movement_points = 0;
}

// ---- battle.feature steps (M2) ----

// --- M26-T3: the bot's market ---

#[then(regex = r"^player (\d+) has fewer scrap than (\d+)$")]
async fn fewer_scrap(w: &mut GameWorld, player: u8, scrap: u16) {
    let p = w
        .game
        .as_ref()
        .unwrap()
        .players
        .iter()
        .find(|p| p.id == player)
        .unwrap();
    assert!(p.scrap < scrap, "the bot did not spend its scrap");
}

#[then(regex = r"^player (\d+) has more cells than (\d+)$")]
async fn more_cells(w: &mut GameWorld, player: u8, cells: u16) {
    let p = w
        .game
        .as_ref()
        .unwrap()
        .players
        .iter()
        .find(|p| p.id == player)
        .unwrap();
    assert!(p.cells > cells, "the bot still has no cells");
}

#[then(regex = r"^player (\d+) has (\d+) scrap exactly$")]
async fn scrap_exactly(w: &mut GameWorld, player: u8, scrap: u16) {
    let p = w
        .game
        .as_ref()
        .unwrap()
        .players
        .iter()
        .find(|p| p.id == player)
        .unwrap();
    assert_eq!(p.scrap, scrap, "the bot traded without a market");
}

// The same text as a Given, because cucumber-rs validates the keyword order.
#[given(regex = r"^the defender holds a (fort|citadel|castle)$")]
async fn defender_holds_given(w: &mut GameWorld, level: String) {
    defender_holds(w, level).await;
}

#[given("a round ends")]
async fn round_ends_given(w: &mut GameWorld) {
    round_ends(w).await;
}

// --- M30-T3: the blacksmith ---

#[when(regex = r"^player (\d+) buys a (ballista|catapult)$")]
async fn buys_machine(w: &mut GameWorld, _player: u8, kind: String) {
    let res = w.game.as_mut().unwrap().apply(Intent::BuyMachine { kind });
    w.last = Some(res);
}

#[when(regex = r"^player (\d+) tries to buy a (ballista|catapult)(?: again)?$")]
async fn buys_machine_try(w: &mut GameWorld, _player: u8, kind: String) {
    let res = w.game.as_mut().unwrap().apply(Intent::BuyMachine { kind });
    w.last = Some(res);
}

#[then(regex = r#"^player (\d+)'s hero carries "([a-z]+)"$"#)]
async fn hero_carries_machine(w: &mut GameWorld, player: u8, machine: String) {
    let h = w
        .game
        .as_ref()
        .unwrap()
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.first_hero())
        .expect("a hero");
    assert!(
        h.machines.iter().any(|m| m.name() == machine),
        "the hero carries {:?}",
        h.machines
    );
}

#[then(regex = r"^the buy is rejected with ([A-Za-z]+)$")]
async fn buy_rejected(w: &mut GameWorld, want: String) {
    let got = format!("{:?}", w.last.as_ref().unwrap().as_ref().unwrap_err());
    assert_eq!(got, want, "wrong reject for the buy");
}

// --- M30: the machines ---

#[when(regex = r"^the attacker carries a (ballista|catapult)$")]
async fn attacker_machine(w: &mut GameWorld, kind: String) {
    let k = if kind == "ballista" {
        rustlands_core::game::MachineKind::Ballista
    } else {
        rustlands_core::game::MachineKind::Catapult
    };
    w.battle
        .as_mut()
        .expect("a battle")
        .set_machines(0, vec![k]);
}

#[when("a round ends")]
async fn round_ends(w: &mut GameWorld) {
    let b = w.battle.as_mut().expect("a battle");
    // One full cycle of the queue rolls the round, which is where the machines
    // fire; drive the real path rather than calling the private hook.
    let n = b.queue.len().max(1);
    for _ in 0..n {
        b.advance();
    }
}

#[then(regex = r"^the raiders have taken ballista damage$")]
async fn ballista_hit(w: &mut GameWorld) {
    let b = w.battle.as_ref().expect("a battle");
    let s = b.stacks.iter().find(|s| s.unit.kind == "raiders").unwrap();
    assert!(s.pool < s.initial_pool, "the ballista did not fire");
}

#[then(regex = r"^the raiders took no ballista damage$")]
async fn ballista_missed(w: &mut GameWorld) {
    let b = w.battle.as_ref().expect("a battle");
    let s = b.stacks.iter().find(|s| s.unit.kind == "raiders").unwrap();
    assert_eq!(s.pool, s.initial_pool, "something fired without a machine");
}

#[then("a wall segment is down")]
async fn wall_breached(w: &mut GameWorld) {
    let b = w.battle.as_ref().expect("a battle");
    assert!(
        b.walls.iter().any(|w| w.hp == 0),
        "the catapult broke nothing"
    );
}

// --- M29-T1: the deeper ladder ---

#[then(regex = r#"^the (settlers|swarm) line is "([a-z ,]+)"$"#)]
async fn faction_line(_w: &mut GameWorld, faction: String, line: String) {
    let want: rustlands_core::game::Faction = if faction == "settlers" {
        rustlands_core::game::Faction::Settlers
    } else {
        rustlands_core::game::Faction::Swarm
    };
    let mut got: Vec<&str> = rustlands_core::game::unit_kinds()
        .iter()
        .copied()
        .filter(|k| rustlands_core::game::faction_of_kind(k) == Some(want))
        .collect();
    got.extend(
        rustlands_core::game::unit_kinds_top()
            .iter()
            .copied()
            .filter(|k| rustlands_core::game::faction_of_kind(k) == Some(want)),
    );
    assert_eq!(got.join(", "), line, "the faction's line");
}

#[then(regex = r"^upgrading ([a-z ]+) costs (\d+) each$")]
async fn upgrade_costs(_w: &mut GameWorld, kind: String, price: u16) {
    let got = rustlands_core::game::upgrade_price(&kind).expect("an upgrade price");
    assert_eq!(got, price, "{kind}'s upgrade price");
}

#[then(regex = r"^([a-z ]+) cost (\d+) cells$")]
async fn kind_costs(_w: &mut GameWorld, kind: String, price: u16) {
    let tier = rustlands_core::game::unit_tier(&kind).expect("a kind of the catalog");
    assert_eq!(tier.price, price, "{kind}'s price");
}

// --- M28-T1: the scenario's goal ---

#[given(regex = r"^the objective is to capture the town at \((\d+),(\d+)\)$")]
async fn objective_capture(w: &mut GameWorld, x: u8, y: u8) {
    // The town starts with player 2, so player 1 has to take it.
    w.game.as_mut().unwrap().objective = Some(rustlands_core::game::Objective::CaptureTown {
        pos: Pos { x, y },
        from: 2,
    });
}

#[given(regex = r"^the day limit is (\d+) days?$")]
async fn day_limit(w: &mut GameWorld, days: u32) {
    w.game.as_mut().unwrap().day_limit = Some(days);
}

#[when(regex = r"^player (\d+) captures the town at \((\d+),(\d+)\)$")]
async fn captures(w: &mut GameWorld, player: u8, x: u8, y: u8) {
    let events = w.game.as_mut().unwrap().capture_town(Pos { x, y }, player);
    w.last = Some(Ok(events));
}

#[then(regex = r"^player (\d+) has won$")]
async fn has_won(w: &mut GameWorld, player: u8) {
    assert_eq!(
        w.game.as_ref().unwrap().winner,
        Some(player),
        "the match's winner"
    );
}

#[then(regex = r#"^the win reads "([^"]+)"$"#)]
async fn win_reads(w: &mut GameWorld, why: String) {
    assert_eq!(
        w.game.as_ref().unwrap().win_reason.as_deref(),
        Some(why.as_str())
    );
}

#[then("the match names a winner")]
async fn match_has_winner(w: &mut GameWorld) {
    assert!(w.game.as_ref().unwrap().winner.is_some(), "no winner");
}

#[then("the match names no winner")]
async fn match_has_no_winner(w: &mut GameWorld) {
    assert!(
        w.game.as_ref().unwrap().winner.is_none(),
        "a winner already"
    );
}

#[then(regex = r#"^the objective reads "([^"]+)"$"#)]
async fn objective_reads(w: &mut GameWorld, want: String) {
    let got = w
        .game
        .as_ref()
        .unwrap()
        .objective_text()
        .unwrap_or_default();
    assert_eq!(got, want, "the scenario's line");
}

#[then(regex = r"^the day limit is (\d+)$")]
async fn day_limit_is(w: &mut GameWorld, days: u32) {
    assert_eq!(w.game.as_ref().unwrap().day_limit, Some(days));
}

#[then(regex = r"^the view carries (\d+) days left$")]
async fn days_left(w: &mut GameWorld, days: u32) {
    let m = w.game.as_mut().unwrap();
    let v = m.view_for("m", 60, 1);
    assert_eq!(v.days_left, Some(days), "the countdown");
}

#[then("the view carries no objective")]
async fn no_objective(w: &mut GameWorld) {
    let m = w.game.as_mut().unwrap();
    let v = m.view_for("m", 60, 1);
    assert!(v.objective.is_none(), "a sandbox match named a goal");
}

#[then("the win says it is out of time")]
async fn win_out_of_time(w: &mut GameWorld) {
    let reason = w
        .game
        .as_ref()
        .unwrap()
        .win_reason
        .clone()
        .unwrap_or_default();
    assert!(
        reason.starts_with("out of time"),
        "the reason reads {reason}"
    );
}

// --- M27-T2: hand-offs ---

#[when(regex = r#"^"([A-Za-z]+)" hands (\d+) ([a-z ]+) to "([A-Za-z]+)"$"#)]
async fn hands_off(w: &mut GameWorld, from: String, count: u16, kind: String, to: String) {
    let res = w.game.as_mut().unwrap().apply(Intent::HandOff {
        from,
        to,
        kind,
        count,
    });
    w.last = Some(res);
}

#[when(
    regex = r#"^player (\d+) tries to hand (\d+) ([a-z ]+) from "([A-Za-z]+)" to "([A-Za-z]+)"$"#
)]
async fn hands_off_try(
    w: &mut GameWorld,
    _player: u8,
    count: u16,
    kind: String,
    from: String,
    to: String,
) {
    let res = w.game.as_mut().unwrap().apply(Intent::HandOff {
        from,
        to,
        kind,
        count,
    });
    w.last = Some(res);
}

#[then(regex = r"^the hand-off is rejected with ([A-Za-z]+)$")]
async fn hand_off_rejected(w: &mut GameWorld, want: String) {
    let got = format!("{:?}", w.last.as_ref().unwrap().as_ref().unwrap_err());
    assert_eq!(got, want, "wrong reject for the hand-off");
}

// --- M27-T1: the roster ---

#[given(
    regex = r"^player (\d+) fields a second hero at \((\d+),(\d+)\) with (\d+) movement points$"
)]
async fn second_hero(w: &mut GameWorld, player: u8, x: u8, y: u8, mp: u16) {
    let game = w.game.as_mut().unwrap();
    game.hire_hero(player).expect("a second hire");
    let name = game
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.heroes.last())
        .map(|h| h.name.clone())
        .expect("the new hero");
    let h = game.hero_mut(&name);
    h.pos = Pos { x, y };
    h.movement_points = mp;
}

#[when(regex = r#"^the aftermath slays "([A-Za-z]+)"$"#)]
async fn aftermath_slays_named(w: &mut GameWorld, name: String) {
    let events = w.game.as_mut().unwrap().kill_hero_named(&name);
    w.last = Some(Ok(events));
}

#[when(regex = r"^player (\d+) fills the roster with (\d+) heroes$")]
async fn hire_many(w: &mut GameWorld, player: u8, times: u8) {
    let game = w.game.as_mut().unwrap();
    for _ in 0..times {
        game.hire_hero(player).expect("a hire of the roster");
    }
}

#[then(regex = r"^player (\d+) fields (\d+) heroes$")]
async fn fields_heroes(w: &mut GameWorld, player: u8, count: usize) {
    let p = w
        .game
        .as_ref()
        .unwrap()
        .players
        .iter()
        .find(|p| p.id == player)
        .unwrap();
    assert_eq!(p.heroes.len(), count, "the seat's roster");
}

// --- M26-T1: the market ---

fn resource_named(name: &str) -> Resource {
    match name {
        "scrap" => Resource::Scrap,
        "cells" => Resource::Cells,
        _ => Resource::Components,
    }
}

#[when(regex = r"^player (\d+) trades (\d+) ([a-z]+) for ([a-z]+)$")]
async fn trade(w: &mut GameWorld, _player: u8, amount: u16, give: String, take: String) {
    let res = w.game.as_mut().unwrap().apply(Intent::Trade {
        give: resource_named(&give),
        take: resource_named(&take),
        amount,
    });
    w.last = Some(res);
}

#[when(regex = r"^player (\d+) tries to trade (\d+) ([a-z]+) for ([a-z]+)$")]
async fn trade_try(w: &mut GameWorld, _player: u8, amount: u16, give: String, take: String) {
    let res = w.game.as_mut().unwrap().apply(Intent::Trade {
        give: resource_named(&give),
        take: resource_named(&take),
        amount,
    });
    w.last = Some(res);
}

#[then(regex = r"^the trade is rejected with ([A-Za-z]+)$")]
async fn trade_rejected(w: &mut GameWorld, want: String) {
    let got = format!("{:?}", w.last.as_ref().unwrap().as_ref().unwrap_err());
    assert_eq!(got, want, "wrong reject for the trade");
}

// --- M25-T3: the bot and the map's teachers ---

#[given(regex = r"^player (\d+) has drunk from the stone at \((\d+),(\d+)\)$")]
async fn drank_from_stone(w: &mut GameWorld, player: u8, x: u8, y: u8) {
    let game = w.game.as_mut().unwrap();
    if let Some(s) = game.stones.iter_mut().find(|s| s.pos == Pos { x, y }) {
        s.used.push(player);
    }
}

// --- M25-T2: the wilds sell creatures ---

#[given(regex = r"^a dwelling of ([a-z ]+) on \((\d+),(\d+)\) with (\d+) ([a-z ]+) guarding it$")]
async fn dwelling_guarded(
    w: &mut GameWorld,
    kind: String,
    x: u8,
    y: u8,
    count: u16,
    guard: String,
) {
    let kind_static = rustlands_core::battle::unit_kind(&kind).kind;
    let g = w.game.as_mut().unwrap();
    g.place_dwelling(
        Pos { x, y },
        kind_static,
        vec![(count, rustlands_core::battle::unit_kind(&guard))],
    );
}

#[given(
    regex = r"^a dwelling of ([a-z ]+) on \((\d+),(\d+)\) flagged to player (\d+) with (\d+) ([a-z ]+) in stock$"
)]
async fn dwelling_flagged(
    w: &mut GameWorld,
    kind: String,
    x: u8,
    y: u8,
    player: u8,
    stock: u16,
    _stock_kind: String,
) {
    let kind_static = rustlands_core::battle::unit_kind(&kind).kind;
    let g = w.game.as_mut().unwrap();
    g.place_dwelling(Pos { x, y }, kind_static, vec![]);
    g.flag_dwelling(Pos { x, y }, player);
    if let Some(d) = g.dwellings.iter_mut().find(|d| d.pos == Pos { x, y }) {
        d.stock = stock;
    }
}

#[when(regex = r"^player (\d+) recruits (\d+) ([a-z ]+) at \((\d+),(\d+)\)$")]
async fn recruit_at(w: &mut GameWorld, _player: u8, count: u16, _kind: String, x: u8, y: u8) {
    let res = w.game.as_mut().unwrap().apply(Intent::RecruitAt {
        pos: Pos { x, y },
        count,
    });
    w.last = Some(res);
}

#[when(regex = r"^player (\d+) tries to recruit (\d+) ([a-z ]+) at \((\d+),(\d+)\)$")]
async fn recruit_at_try(w: &mut GameWorld, _player: u8, count: u16, _kind: String, x: u8, y: u8) {
    let res = w.game.as_mut().unwrap().apply(Intent::RecruitAt {
        pos: Pos { x, y },
        count,
    });
    w.last_recruit = Some(res.map(|_| ()));
}

#[then(regex = r"^the dwelling at \((\d+),(\d+)\) holds (\d+) ([a-z ]+)$")]
async fn dwelling_holds(w: &mut GameWorld, x: u8, y: u8, stock: u16, _kind: String) {
    let d = w
        .game
        .as_ref()
        .unwrap()
        .dwellings
        .iter()
        .find(|d| d.pos == Pos { x, y })
        .expect("a dwelling stands there");
    assert_eq!(d.stock, stock, "the dwelling's stock");
}

// --- M25-T1: the map teaches ---

#[given(regex = r"^a learning stone on \((\d+),(\d+)\)$")]
async fn stone_on(w: &mut GameWorld, x: u8, y: u8) {
    w.game.as_mut().unwrap().place_stone(Pos { x, y });
}

#[given(regex = r"^an arena on \((\d+),(\d+)\)$")]
async fn arena_on(w: &mut GameWorld, x: u8, y: u8) {
    w.game.as_mut().unwrap().place_arena(Pos { x, y });
}

#[when(regex = r"^player (\d+) walks away from \((\d+),(\d+)\) and back$")]
async fn walk_away_and_back(w: &mut GameWorld, player: u8, x: u8, y: u8) {
    let game = w.game.as_mut().unwrap();
    let name = game
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.first_hero())
        .map(|h| h.name.clone())
        .unwrap();
    let away = Pos {
        x: if x > 0 { x - 1 } else { x + 1 },
        y,
    };
    game.hero_mut(&name).movement_points = 1500;
    let _ = game.apply(Intent::Move {
        hero: name.clone(),
        dest: away,
    });
    game.hero_mut(&name).movement_points = 1500;
    let res = game.apply(Intent::Move {
        hero: name,
        dest: Pos { x, y },
    });
    w.last = Some(res);
}

#[then(regex = r"^the arena asks player (\d+) for a stat$")]
async fn arena_asks(w: &mut GameWorld, player: u8) {
    let pending = w
        .game
        .as_ref()
        .unwrap()
        .pending_arena
        .expect("an arena should be asking");
    assert_eq!(pending.player, player, "the wrong seat is asked");
}

#[then("the arena asks nobody anything")]
async fn arena_silent(w: &mut GameWorld) {
    assert!(
        w.game.as_ref().unwrap().pending_arena.is_none(),
        "the arena is still asking"
    );
}

#[when(regex = r"^player (\d+) picks (attack|defense) at the arena$")]
async fn pick_arena(w: &mut GameWorld, _player: u8, stat: String) {
    let pick = if stat == "attack" { 0 } else { 1 };
    let res = w.game.as_mut().unwrap().apply(Intent::ChooseArena { pick });
    w.last = Some(res);
}

#[then(regex = r"^player (\d+)'s hero fights with (\d+) attack$")]
async fn hero_attack(w: &mut GameWorld, player: u8, attack: i32) {
    let h = w
        .game
        .as_ref()
        .unwrap()
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.first_hero())
        .expect("a hero");
    assert_eq!(i32::from(h.attack), attack, "the hero's attack");
}

// --- M24-T1: the factions ---

#[then(regex = r"^player (\d+) plays the (settlers|swarm) faction$")]
async fn plays_faction(w: &mut GameWorld, player: u8, faction: String) {
    let p = w
        .game
        .as_ref()
        .unwrap()
        .players
        .iter()
        .find(|p| p.id == player)
        .unwrap();
    assert_eq!(p.faction.name(), faction, "the seat's faction");
}

#[then(regex = r#"^player (\d+)'s town sells "([a-z ]+)"$"#)]
async fn town_sells(w: &mut GameWorld, player: u8, kind: String) {
    let m = w.game.as_ref().unwrap();
    let t = m.towns.iter().find(|t| t.owner == player).unwrap();
    let sells = m.sellable_kinds(t.faction, t);
    assert!(
        sells.contains(&kind),
        "the town sells {sells:?}, not {kind}"
    );
}

#[then(regex = r#"^player (\d+)'s town does not sell "([a-z ]+)"$"#)]
async fn town_sells_not(w: &mut GameWorld, player: u8, kind: String) {
    let m = w.game.as_ref().unwrap();
    let t = m.towns.iter().find(|t| t.owner == player).unwrap();
    let sells = m.sellable_kinds(t.faction, t);
    assert!(
        !sells.contains(&kind),
        "the town sells {kind} and should not"
    );
}

#[then(regex = r"^player (\d+)'s town pool holds no ([a-z ]+)$")]
async fn pool_holds_none(w: &mut GameWorld, player: u8, kind: String) {
    let t = w
        .game
        .as_ref()
        .unwrap()
        .towns
        .iter()
        .find(|t| t.owner == player)
        .unwrap();
    let held: u16 = t
        .available
        .iter()
        .filter(|s| s.unit.kind == kind)
        .map(|s| s.count)
        .sum();
    assert_eq!(held, 0, "the pool stocked a foreign kind");
}

#[then(regex = r"^player (\d+)'s town pool sells ([a-z ]+)$")]
async fn pool_sells(w: &mut GameWorld, player: u8, kind: String) {
    let t = w
        .game
        .as_ref()
        .unwrap()
        .towns
        .iter()
        .find(|t| t.owner == player)
        .unwrap();
    let held: u16 = t
        .available
        .iter()
        .filter(|s| s.unit.kind == kind)
        .map(|s| s.count)
        .sum();
    assert!(held > 0, "the pool has no {kind} to sell");
}

// --- M23-T2: the bot's composition ---

#[then(regex = r"^player (\d+)'s town garrison holds an? ([a-z ]+) stack$")]
async fn garrison_has_kind(w: &mut GameWorld, player: u8, kind: String) {
    let t = w
        .game
        .as_ref()
        .unwrap()
        .towns
        .iter()
        .find(|t| t.owner == player)
        .unwrap();
    assert!(
        t.garrison
            .iter()
            .any(|s| s.unit.kind == kind && s.count > 0),
        "the garrison holds no {kind}: {:?}",
        t.garrison
            .iter()
            .map(|s| (s.unit.kind, s.count))
            .collect::<Vec<_>>()
    );
}

#[then(regex = r"^player (\d+)'s town garrison does not hold an? ([a-z ]+) stack$")]
async fn garrison_lacks_kind(w: &mut GameWorld, player: u8, kind: String) {
    let t = w
        .game
        .as_ref()
        .unwrap()
        .towns
        .iter()
        .find(|t| t.owner == player)
        .unwrap();
    assert!(
        !t.garrison
            .iter()
            .any(|s| s.unit.kind == kind && s.count > 0),
        "the garrison bought a {kind} it did not need"
    );
}

#[then(regex = r"^player (\d+)'s town garrison holds one stack$")]
async fn garrison_one(w: &mut GameWorld, player: u8) {
    let t = w
        .game
        .as_ref()
        .unwrap()
        .towns
        .iter()
        .find(|t| t.owner == player)
        .unwrap();
    assert_eq!(
        t.garrison.len(),
        1,
        "one rung a turn, got {:?}",
        t.garrison
            .iter()
            .map(|s| (s.unit.kind, s.count))
            .collect::<Vec<_>>()
    );
}

// --- M23-T1: the bot builds ---

#[then(regex = r"^player (\d+)'s town queue holds one building$")]
async fn queue_holds_one(w: &mut GameWorld, player: u8) {
    let t = w
        .game
        .as_ref()
        .unwrap()
        .towns
        .iter()
        .find(|t| t.owner == player)
        .unwrap();
    // One rung a turn: the queue is a single slot, and it is occupied.
    assert!(t.build_queue.is_some(), "the bot queued nothing at all");
}

// --- M22-T3: the abilities ---

#[then(regex = r"^([a-z ]+) fight with ([a-z ]+)$")]
async fn creature_ability(_w: &mut GameWorld, kind: String, name: String) {
    let ability = rustlands_core::game::unit_ability(&kind)
        .unwrap_or_else(|| panic!("{kind} has no ability"));
    assert_eq!(rustlands_core::game::ability_name(ability), name);
}

#[then(regex = r"^([a-z ]+) have no ability$")]
async fn no_ability(_w: &mut GameWorld, kind: String) {
    assert!(
        rustlands_core::game::unit_ability(&kind).is_none(),
        "{kind} should stay plain"
    );
}

/// Puts the actor next to the target so melee can land (the fixture deploys on
/// opposite edges).
fn square_up(w: &mut GameWorld, actor: &str, target: &str) {
    let b = w.battle.as_mut().expect("a battle is open");
    let pos = b
        .stacks
        .iter()
        .find(|s| s.unit.kind == target)
        .expect("target stack")
        .pos;
    let next_to = rustlands_core::battle::hex_neighbors(pos)[0];
    b.place(actor, next_to);
}

#[when(regex = r"^the wolves strike the riflemen$")]
async fn wolves_strike(w: &mut GameWorld) {
    square_up(w, "dire wolves", "riflemen");
    let b = w.battle.as_mut().unwrap();
    let target = b
        .stacks
        .iter()
        .find(|s| s.unit.kind == "riflemen")
        .unwrap()
        .pos;
    b.strike("dire wolves", target).expect("the wolves land");
}

#[then(regex = r"^the riflemen lost more than one wolf's blow$")]
async fn wolves_double(w: &mut GameWorld) {
    let b = w.battle.as_ref().unwrap();
    let lost = {
        let s = b.stacks.iter().find(|s| s.unit.kind == "riflemen").unwrap();
        s.initial_pool - s.pool
    };
    let wolf = b
        .stacks
        .iter()
        .find(|s| s.unit.kind == "dire wolves")
        .unwrap();
    // One blow of two wolves, before any coefficient: the double strike must
    // land twice that.
    let one = 2 * u64::from(wolf.unit.damage);
    assert!(
        lost >= 2 * one,
        "the wolves dealt {lost}, one blow is about {one}"
    );
}

#[when(regex = r"^the riflemen wound the revenants and the revenants strike back$")]
async fn revenants_drain(w: &mut GameWorld) {
    square_up(w, "revenants", "riflemen");
    let b = w.battle.as_mut().unwrap();
    let rev = b
        .stacks
        .iter()
        .find(|s| s.unit.kind == "revenants")
        .unwrap()
        .pos;
    b.strike("riflemen", rev)
        .expect("the riflemen wound the revenants");
    let wounded = b
        .stacks
        .iter()
        .find(|s| s.unit.kind == "revenants")
        .unwrap()
        .pool;
    w.battle_wounded = Some(wounded);
    b.strike("revenants", {
        b.stacks
            .iter()
            .find(|s| s.unit.kind == "riflemen")
            .unwrap()
            .pos
    })
    .expect("the revenants strike back");
}

#[then(regex = r"^the revenants stand above their wounded pool$")]
async fn drained(w: &mut GameWorld) {
    let b = w.battle.as_ref().unwrap();
    let now = b
        .stacks
        .iter()
        .find(|s| s.unit.kind == "revenants")
        .unwrap()
        .pool;
    let wounded = w.battle_wounded.expect("the wound was recorded");
    assert!(
        now > wounded,
        "the revenants drank nothing ({wounded} -> {now})"
    );
}

#[when(regex = r"^the raiders strike the stalker once$")]
async fn raiders_strike_stalker(w: &mut GameWorld) {
    square_up(w, "raiders", "stalkers");
    let b = w.battle.as_mut().unwrap();
    let target = b
        .stacks
        .iter()
        .find(|s| s.unit.kind == "stalkers")
        .unwrap()
        .pos;
    b.strike("raiders", target).expect("the raiders swing");
}

#[then(regex = r"^the stalker took no damage$")]
async fn stalker_unharmed(w: &mut GameWorld) {
    let b = w.battle.as_ref().unwrap();
    let s = b.stacks.iter().find(|s| s.unit.kind == "stalkers").unwrap();
    assert_eq!(s.pool, s.initial_pool, "the stalker was hit ({:?})", s.pool);
}

#[when(regex = r"^the raiders stand on the defensive and the marksmen shoot them$")]
async fn pierce_probe(w: &mut GameWorld) {
    let b = w.battle.as_mut().expect("a battle is open");
    b.defend("raiders").expect("the raiders hunker down");
    let target = b
        .stacks
        .iter()
        .find(|s| s.unit.kind == "raiders")
        .unwrap()
        .pos;
    b.shoot("marksmen", target).expect("the shot lands");
}

#[then(regex = r"^the shot landed as if the raiders were bare$")]
async fn pierced(w: &mut GameWorld) {
    let b = w.battle.as_ref().unwrap();
    let raiders = b.stacks.iter().find(|s| s.unit.kind == "raiders").unwrap();
    let lost = raiders.initial_pool - raiders.pool;
    let marksmen = b.stacks.iter().find(|s| s.unit.kind == "marksmen").unwrap();
    // The marksman's attack is its own (no hero here), the raiders' defense is
    // ignored entirely: 100 + 5 × (attack − 0), clamped like the engine does.
    let coeff = (100 + 5 * i32::from(marksmen.unit.attack)).max(10) as u64;
    let full = u64::from(marksmen.count) * u64::from(marksmen.unit.damage) * coeff / 100;
    assert!(
        lost >= full,
        "the shields stopped the shot: {lost} < {full}"
    );
}

// --- M22-T2: the walls ---

#[when(regex = r"^the defender holds a (fort|citadel|castle)$")]
async fn defender_holds(w: &mut GameWorld, level: String) {
    let n = match level.as_str() {
        "fort" => 1,
        "citadel" => 2,
        _ => 3,
    };
    w.battle.as_mut().expect("a battle is open").set_siege(n);
}

#[then(regex = r"^the battle map has (\d+) wall segments of (\d+) hit points$")]
async fn wall_segments(w: &mut GameWorld, segments: usize, hp: u16) {
    let b = w.battle.as_ref().expect("a battle is open");
    assert_eq!(b.walls.len(), segments, "wall segments");
    for seg in &b.walls {
        assert_eq!((seg.hp, seg.hp_max), (hp, hp), "segment hit points");
    }
}

#[then(regex = r"^the defender has (\d+) towers?$")]
async fn tower_count(w: &mut GameWorld, towers: u8) {
    assert_eq!(w.battle.as_ref().unwrap().towers, towers, "towers");
}

#[then("the battle map has no wall")]
async fn no_wall(w: &mut GameWorld) {
    assert!(
        w.battle.as_ref().unwrap().walls.is_empty(),
        "no wall expected"
    );
}

#[when(regex = r"^the archers shoot the wall at \((\d+),(\d+)\) down$")]
async fn shoot_wall_down(w: &mut GameWorld, col: u8, row: u8) {
    let b = w.battle.as_mut().expect("a battle is open");
    let target = rustlands_core::battle::Hex { col, row };
    // Break it the way a real turn would: blows until the segment falls.
    for _ in 0..40 {
        if b.walls.iter().any(|seg| seg.pos == target && seg.hp == 0) {
            break;
        }
        b.strike("archers", target)
            .expect("a blow at the wall lands");
    }
}

#[then(regex = r"^the wall segment at \((\d+),(\d+)\) is down$")]
async fn wall_down(w: &mut GameWorld, col: u8, row: u8) {
    let b = w.battle.as_ref().expect("a battle is open");
    let seg = b
        .walls
        .iter()
        .find(|seg| seg.pos == rustlands_core::battle::Hex { col, row })
        .expect("a segment at that hex");
    assert_eq!(seg.hp, 0, "the segment still stands");
}

#[then("the towers fire and the riflemen take damage")]
async fn towers_fire(w: &mut GameWorld) {
    let b = w.battle.as_mut().expect("a battle is open");
    let pool_of = |b: &rustlands_core::battle::Battle| {
        b.stacks
            .iter()
            .find(|s| s.unit.kind == "riflemen")
            .unwrap()
            .pool
    };
    let before = pool_of(b);
    b.towers_fire();
    let after = pool_of(b);
    assert!(
        after < before,
        "the towers did no damage ({before} -> {after})"
    );
}

#[when(regex = r"^the riflemen walk to the wall at \((\d+),(\d+)\)$")]
async fn walk_into_wall(w: &mut GameWorld, col: u8, row: u8) {
    let b = w.battle.as_mut().expect("a battle is open");
    let res = b.walk("riflemen", rustlands_core::battle::Hex { col, row });
    w.battle_last = Some(res);
}

// --- M22-T1: morale and luck ---

#[then(regex = r#"^"([a-z ]+)" stand with morale (-?\d+)$"#)]
async fn stack_morale(w: &mut GameWorld, kind: String, morale: i8) {
    let b = w.battle.as_ref().expect("a battle is open");
    let s = b
        .stacks
        .iter()
        .find(|s| s.unit.kind == kind)
        .expect("stack in the battle");
    assert_eq!(s.morale, morale, "{kind} morale");
}

#[then(regex = r"^the ([a-z ]+) stand with morale (-?\d+)$")]
async fn stack_morale_plain(w: &mut GameWorld, kind: String, morale: i8) {
    stack_morale(w, kind, morale).await;
}

#[when(regex = r"^the attacker fights with a morale bonus of (-?\d+)$")]
async fn attacker_morale_bonus(w: &mut GameWorld, bonus: i8) {
    w.battle
        .as_mut()
        .expect("a battle is open")
        .set_morale_bonus(0, bonus)
        .expect("side 0 is valid");
}

#[when(regex = r"^the attacker's stacks fight with luck (-?\d+)$")]
async fn attacker_luck(w: &mut GameWorld, luck: i8) {
    w.battle
        .as_mut()
        .expect("a battle is open")
        .set_luck(0, luck)
        .expect("side 0 is valid");
}

#[when(regex = r"^the riflemen strike the raiders for (\d+) hit points$")]
async fn strike_probe(w: &mut GameWorld, _hp: u64) {
    let b = w.battle.as_mut().expect("a battle is open");
    let target = b
        .stacks
        .iter()
        .find(|s| s.unit.kind == "raiders")
        .expect("raiders in the battle")
        .pos;
    // The fixture deploys on opposite edges; melee needs a neighbour.
    let next_to = rustlands_core::battle::hex_neighbors(target)[0];
    b.place("riflemen", next_to);
    b.strike("riflemen", target).expect("the strike lands");
}

#[then(regex = r"^the raiders lost at least (\d+) hit points$")]
async fn raiders_lost(w: &mut GameWorld, hp: u64) {
    let b = w.battle.as_ref().expect("a battle is open");
    let s = b
        .stacks
        .iter()
        .find(|s| s.unit.kind == "raiders")
        .expect("raiders in the battle");
    let lost = s.initial_pool - s.pool;
    assert!(
        lost >= hp,
        "the raiders lost {lost}, expected at least {hp}"
    );
}

#[when("the battle resolves twice from the same armies")]
async fn resolve_twice(_w: &mut GameWorld) {}

#[then("both fights end on the same round with the same survivors")]
async fn resolve_twice_check(w: &mut GameWorld) {
    let open = w.battle.as_ref().expect("a battle is open");
    let side_of = |side: u8| {
        open.stacks
            .iter()
            .filter(|s| s.side == side)
            .map(|s| (s.count, s.unit))
            .collect::<Vec<_>>()
    };
    let (att, def) = (side_of(0), side_of(1));
    let mut a = rustlands_core::battle::Battle::new(att.clone(), def.clone());
    let mut b = rustlands_core::battle::Battle::new(att, def);
    a.autoplay();
    b.autoplay();
    assert_eq!(a.winner, b.winner, "the same armies rolled two winners");
    assert_eq!(a.round, b.round, "the same armies took two lengths");
    let survivors = |x: &rustlands_core::battle::Battle| {
        (0u8..=1)
            .map(|side| {
                x.survivors(side)
                    .iter()
                    .map(|s| format!("{} {}", s.count, s.unit.kind))
                    .collect::<Vec<_>>()
                    .join("; ")
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        survivors(&a),
        survivors(&b),
        "the same armies left two armies"
    );
    w.battle = Some(a);
}

#[given(regex = r#"a battle with attacker stacks "([^"]+?)" and defender stacks "([^"]+?)""#)]
async fn new_battle(w: &mut GameWorld, attacker: String, defender: String) {
    // M19-T1: the fixture's attacker is a hero, so it carries the starter book;
    // a defender hero brings its own when a scenario gives it a pool.
    let mut b = rustlands_core::battle::Battle::new(
        rustlands_core::battle::parse_army(&attacker),
        rustlands_core::battle::parse_army(&defender),
    );
    let book = [
        rustlands_core::game::SpellKind::StaticBurst,
        rustlands_core::game::SpellKind::Overcharge,
    ];
    b.set_spells(0, &book).unwrap();
    w.battle = Some(b);
}

#[then(regex = r#""(\w+?)" stand in column (\d+)"#)]
async fn deployed_column(w: &mut GameWorld, word: String, col: u8) {
    let battle = w.battle.as_ref().unwrap();
    let kind = rustlands_core::battle::unit_kind(&word).kind;
    assert!(battle
        .stacks
        .iter()
        .any(|s| s.unit.kind == kind && s.pos.col == col));
}

#[then(regex = r#"the acting order of round 1 is "([^"]+?)""#)]
async fn round_order(w: &mut GameWorld, expected: String) {
    let battle = w.battle.as_ref().unwrap();
    let order: Vec<String> = battle
        .round1_order()
        .iter()
        .map(|s| format!("{} {}", s.count, s.unit.kind))
        .collect();
    assert_eq!(order.join(", "), expected);
}

#[given(regex = r#"the (\w+?) are placed at \((\d+),(\d+)\)"#)]
async fn place_stack(w: &mut GameWorld, word: String, col: u8, row: u8) {
    w.battle.as_mut().unwrap().place(
        rustlands_core::battle::unit_kind(&word).kind,
        rustlands_core::battle::Hex { col, row },
    );
}

#[when(regex = r#"the (\w+?) (?:try to )?walk to \((\d+),(\d+)\)"#)]
async fn walk(w: &mut GameWorld, word: String, col: u8, row: u8) {
    w.battle_last = Some(w.battle.as_mut().unwrap().walk(
        rustlands_core::battle::unit_kind(&word).kind,
        rustlands_core::battle::Hex { col, row },
    ));
}

#[when(regex = r#"the (\w+?) strike at \((\d+),(\d+)\)(?: again)?"#)]
async fn strike(w: &mut GameWorld, word: String, col: u8, row: u8) {
    w.battle_last = Some(w.battle.as_mut().unwrap().strike(
        rustlands_core::battle::unit_kind(&word).kind,
        rustlands_core::battle::Hex { col, row },
    ));
}

#[then("the walk is rejected")]
async fn walk_rejected(w: &mut GameWorld) {
    assert!(w.battle_last.as_ref().unwrap().is_err());
}

#[then(regex = r#""(\w+?)" have (\d+) units? left"#)]
async fn units_left(w: &mut GameWorld, word: String, count: u16) {
    let battle = w.battle.as_ref().unwrap();
    let kind = rustlands_core::battle::unit_kind(&word).kind;
    let s = battle.stacks.iter().find(|s| s.unit.kind == kind).unwrap();
    assert_eq!(s.count, count);
}

#[then(regex = r#""(\w+?)" stand at \((\d+),(\d+)\)"#)]
async fn stack_at(w: &mut GameWorld, word: String, col: u8, row: u8) {
    let battle = w.battle.as_ref().unwrap();
    let kind = rustlands_core::battle::unit_kind(&word).kind;
    let s = battle.stacks.iter().find(|s| s.unit.kind == kind).unwrap();
    assert_eq!((s.pos.col, s.pos.row), (col, row));
}

#[then(regex = r#""(\w+?)" have already retaliated this round"#)]
async fn retaliated(w: &mut GameWorld, word: String) {
    let battle = w.battle.as_ref().unwrap();
    let kind = rustlands_core::battle::unit_kind(&word).kind;
    let s = battle.stacks.iter().find(|s| s.unit.kind == kind).unwrap();
    assert_eq!(s.retaliations, 1);
}

#[when("the riflemen strike the raiders four times without killing them")]
async fn four_strikes(w: &mut GameWorld) {
    for _ in 0..4 {
        w.battle
            .as_mut()
            .unwrap()
            .strike("riflemen", rustlands_core::battle::Hex { col: 1, row: 5 })
            .expect("each of the four strikes must land");
    }
}

#[when("every stack has acted and the round rolls over")]
async fn round_rolls(w: &mut GameWorld) {
    let battle = w.battle.as_mut().unwrap();
    for _ in 0..battle.stacks.len() {
        battle.advance();
    }
}

#[then(regex = r#"it is round (\d+)"#)]
async fn round_is(w: &mut GameWorld, round: u32) {
    assert_eq!(w.battle.as_ref().unwrap().round, round);
}

#[when("the battle is quick-resolved")]
async fn quick_resolve(w: &mut GameWorld) {
    let battle = w.battle.as_mut().unwrap();
    battle.autoplay();
}

#[then("the attacker side wins the battle")]
async fn attacker_wins(w: &mut GameWorld) {
    assert_eq!(w.battle.as_ref().unwrap().winner, Some(0));
}

#[then("the defender side wins the battle")]
async fn defender_wins(w: &mut GameWorld) {
    assert_eq!(w.battle.as_ref().unwrap().winner, Some(1));
}

#[then(regex = r#"the (\w+?) are gone from the board"#)]
async fn kind_gone(w: &mut GameWorld, word: String) {
    let kind = rustlands_core::battle::unit_kind(&word).kind;
    let battle = w.battle.as_ref().unwrap();
    assert!(!battle
        .stacks
        .iter()
        .any(|s| s.unit.kind == kind && s.count > 0));
}

#[then(regex = r#""(\w+?)" have not retaliated this round"#)]
async fn not_retaliated(w: &mut GameWorld, word: String) {
    let battle = w.battle.as_ref().unwrap();
    let kind = rustlands_core::battle::unit_kind(&word).kind;
    let s = battle.stacks.iter().find(|s| s.unit.kind == kind).unwrap();
    assert_eq!(s.retaliations, 0);
}

#[then(regex = r#""(\w+?)" have not retaliated again"#)]
async fn not_retaliated_again(w: &mut GameWorld, word: String) {
    let battle = w.battle.as_ref().unwrap();
    let kind = rustlands_core::battle::unit_kind(&word).kind;
    let s = battle.stacks.iter().find(|s| s.unit.kind == kind).unwrap();
    assert_eq!(s.retaliations, 1);
}

#[when(regex = r#"the (\w+?) (?:try to )?shoot at \((\d+),(\d+)\)"#)]
async fn shoot(w: &mut GameWorld, word: String, col: u8, row: u8) {
    w.battle_last = Some(w.battle.as_mut().unwrap().shoot(
        rustlands_core::battle::unit_kind(&word).kind,
        rustlands_core::battle::Hex { col, row },
    ));
}

#[then("the shoot is rejected")]
async fn shoot_rejected(w: &mut GameWorld) {
    assert!(w.battle_last.as_ref().unwrap().is_err());
}

#[when(regex = r#""(\w+?)" wait"#)]
async fn wait_step(w: &mut GameWorld, word: String) {
    let kind = rustlands_core::battle::unit_kind(&word).kind;
    w.battle.as_mut().unwrap().wait(kind).unwrap();
}

#[when(regex = r#""(\w+?)" defend"#)]
async fn defend_step(w: &mut GameWorld, word: String) {
    let kind = rustlands_core::battle::unit_kind(&word).kind;
    w.battle.as_mut().unwrap().defend(kind).unwrap();
}

#[then(regex = r#"the acting order becomes "([^"]+?)""#)]
async fn order_becomes(w: &mut GameWorld, expected: String) {
    assert_eq!(order_text(w), expected);
}

fn order_text(w: &GameWorld) -> String {
    let battle = w.battle.as_ref().unwrap();
    battle
        .current_order()
        .iter()
        .map(|s| format!("{} {}", s.count, s.unit.kind))
        .collect::<Vec<String>>()
        .join(", ")
}

#[then(regex = r#"an encounter is pending at \((\d+),(\d+)\)"#)]
async fn encounter_pending(w: &mut GameWorld, x: u8, y: u8) {
    let events = w.last.as_ref().unwrap().as_ref().unwrap();
    assert!(events.iter().any(|e| matches!(
        e,
        Event::EncounterPending { pos, .. } if pos.x == x && pos.y == y
    )));
}

#[then("the encounter kind is enemy hero")]
async fn encounter_kind_enemy_hero(w: &mut GameWorld) {
    let events = w.last.as_ref().unwrap().as_ref().unwrap();
    assert!(events.iter().any(|e| matches!(
        e,
        Event::EncounterPending {
            kind: rustlands_core::game::EncounterKind::EnemyHero,
            ..
        }
    )));
}

#[then("the encounter kind is a town siege")]
async fn encounter_kind_enemy_town(w: &mut GameWorld) {
    let events = w.last.as_ref().unwrap().as_ref().unwrap();
    assert!(events.iter().any(|e| matches!(
        e,
        Event::EncounterPending {
            kind: rustlands_core::game::EncounterKind::EnemyTown,
            ..
        }
    )));
}

#[then("a town capture is reported")]
async fn town_capture_reported(w: &mut GameWorld) {
    let events = w.last.as_ref().unwrap().as_ref().unwrap();
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::TownCaptured { .. })),
        "no TownCaptured event in {events:?}"
    );
}

#[given(regex = r#"player (\d+)'s town stands at \((\d+),(\d+)\)"#)]
async fn town_stands_at(w: &mut GameWorld, player: u8, x: u8, y: u8) {
    let game = w.game.as_mut().unwrap();
    let t = game.towns.iter_mut().find(|t| t.owner == player).unwrap();
    t.pos = rustlands_core::game::Pos { x, y };
}

fn town_at(w: &GameWorld, x: u8, y: u8) -> &rustlands_core::game::Town {
    w.game
        .as_ref()
        .unwrap()
        .towns
        .iter()
        .find(|t| t.pos.x == x && t.pos.y == y)
        .expect("no town on that tile")
}

#[then(regex = r#"the town at \((\d+),(\d+)\) belongs to player (\d+)"#)]
async fn town_owner(w: &mut GameWorld, x: u8, y: u8, player: u8) {
    assert_eq!(town_at(w, x, y).owner, player, "town owner");
}

#[then(regex = r#"the town at \((\d+),(\d+)\) lists "([^"]*)""#)]
async fn town_at_lists(w: &mut GameWorld, x: u8, y: u8, expected: String) {
    assert_eq!(town_at(w, x, y).buildings.join(", "), expected);
}

#[then(regex = r#"the town at \((\d+),(\d+)\) has (\d+) ([a-z]+) available"#)]
async fn town_at_available(w: &mut GameWorld, x: u8, y: u8, count: u16, kind: String) {
    let got = town_at(w, x, y)
        .available
        .iter()
        .find(|s| s.unit.kind == kind)
        .map(|s| s.count)
        .unwrap_or(0);
    assert_eq!(got, count, "available {kind} at ({x},{y})");
}

#[then(regex = r#""(\w+?)" have some hit points lost"#)]
async fn hp_lost_to_retaliation(w: &mut GameWorld, word: String) {
    let kind = rustlands_core::battle::unit_kind(&word).kind;
    let s = w
        .battle
        .as_ref()
        .unwrap()
        .stacks
        .iter()
        .find(|s| s.unit.kind == kind)
        .unwrap();
    assert!(
        s.pool < s.count as u64 * s.unit.hp as u64,
        "no hit points lost (pool {} = full health for {} units)",
        s.pool,
        s.count
    );
}

#[then(regex = r#"the acting order is "([^"]+?)""#)]
async fn order_is_exact(w: &mut GameWorld, expected: String) {
    assert_eq!(order_text(w), expected);
}

#[then(regex = r#"the attacker's survivors are "([^"]+?)""#)]
async fn survivors_are(w: &mut GameWorld, expected: String) {
    let battle = w.battle.as_ref().unwrap();
    let got: String = battle
        .survivors(0)
        .iter()
        .map(|s| format!("{} {}", s.count, s.unit.kind))
        .collect::<Vec<String>>()
        .join("; ");
    assert_eq!(
        got, expected,
        "survivors per kind differ (computed by quick resolve)"
    );
}

#[then(
    regex = r#"player (\d+)'s town stands at \((\d+),(\d+)\) and player (\d+)'s at \((\d+),(\d+)\)"#
)]
async fn towns_seeded(w: &mut GameWorld, p1: u8, x1: u8, y1: u8, p2: u8, x2: u8, y2: u8) {
    let game = w.game.as_ref().unwrap();
    for (owner, pos) in [(p1, (x1, y1)), (p2, (x2, y2))] {
        let t = game
            .towns
            .iter()
            .find(|t| t.owner == owner)
            .unwrap_or_else(|| panic!("player {owner} has no town"));
        assert_eq!((t.pos.x, t.pos.y), pos);
    }
}

#[given(regex = r#"player (\d+)'s town garrison holds (\d+) raiders"#)]
async fn town_garrison(w: &mut GameWorld, player: u8, count: u16) {
    let game = w.game.as_mut().unwrap();
    let t = game
        .towns
        .iter_mut()
        .find(|t| t.owner == player)
        .expect("the player has no town");
    t.garrison = vec![rustlands_core::game::HeroStack {
        unit: rustlands_core::battle::unit_kind("raiders"),
        count,
    }];
}

#[when(
    regex = r#"player (\d+) (?:tries to )?moves? (\d+|all) ([a-z]+) from the (army|garrison) to the (garrison|army)"#
)]
async fn garrison_transfer(
    w: &mut GameWorld,
    player: u8,
    count: String,
    unit: String,
    from: String,
    _to: String,
) {
    let game = w.game.as_mut().unwrap();
    let stack = game
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.first_hero())
        .and_then(|h| h.army.iter().find(|s| s.unit.kind == unit))
        .map(|s| s.count)
        .or_else(|| {
            game.towns
                .iter()
                .find(|t| t.owner == player)
                .and_then(|t| t.garrison.iter().find(|s| s.unit.kind == unit))
                .map(|s| s.count)
        })
        .unwrap_or(0);
    let n = if count == "all" {
        stack
    } else {
        count.parse().expect("a numeric transfer count")
    };
    let res = game.garrison_transfer(player, from == "army", &unit, n);
    w.last_transfer = Some(res);
}

#[then(regex = r#"the army of "([^"]+?)" reads "([^"]*)""#)]
async fn army_reads(w: &mut GameWorld, name: String, expected: String) {
    let hero = w.game.as_ref().unwrap().hero(&name);
    let got = hero
        .army
        .iter()
        .map(|s| format!("{} {}", s.count, s.unit.kind))
        .collect::<Vec<_>>()
        .join("; ");
    assert_eq!(got, expected);
}

#[when(regex = r#"player (\d+) (?:builds|tries to build) the ([a-z0-9_]+)$"#)]
async fn build_building(w: &mut GameWorld, player: u8, building: String) {
    let res = w.game.as_mut().unwrap().build(player, &building);
    w.last_build = Some(res);
}

#[when(regex = r#"player (\d+) (?:recruits|tries to recruit) (\d+) ([a-z]+)$"#)]
async fn recruit_units(w: &mut GameWorld, player: u8, count: u16, unit: String) {
    w.last_recruit = Some(w.game.as_mut().unwrap().recruit(player, &unit, count));
}

#[given(regex = r#"player (\d+) has (\d+) scrap and (\d+) cells$"#)]
async fn give_stock(w: &mut GameWorld, player: u8, scrap: u16, cells: u16) {
    give_stock_full(w, player, scrap, cells, 0);
}

#[given(regex = r#"player (\d+) has (\d+) scrap and (\d+) cells and (\d+) components"#)]
async fn give_stock_components(
    w: &mut GameWorld,
    player: u8,
    scrap: u16,
    cells: u16,
    components: u16,
) {
    give_stock_full(w, player, scrap, cells, components);
}

fn give_stock_full(w: &mut GameWorld, player: u8, scrap: u16, cells: u16, components: u16) {
    let p = w
        .game
        .as_mut()
        .unwrap()
        .players
        .iter_mut()
        .find(|p| p.id == player)
        .unwrap();
    p.scrap = scrap;
    p.cells = cells;
    p.components = components;
}

#[then("the build is rejected")]
async fn build_rejected(w: &mut GameWorld) {
    assert!(w.last_build.as_ref().unwrap().is_err());
}

#[then("the recruit is rejected")]
async fn recruit_rejected(w: &mut GameWorld) {
    assert!(w.last_recruit.as_ref().unwrap().is_err());
}

#[then(regex = r#"player (\d+) has (\d+) cells$"#)]
async fn cells_stock(w: &mut GameWorld, player: u8, cells: u16) {
    assert_eq!(stock_of(w, player).cells, cells, "cells stock");
}

#[then(regex = r#"player (\d+) has (\d+) scrap and (\d+) cells$"#)]
async fn stock_is(w: &mut GameWorld, player: u8, scrap: u16, cells: u16) {
    let p = stock_of(w, player);
    assert_eq!(p.scrap, scrap, "scrap stock");
    assert_eq!(p.cells, cells, "cells stock");
}

#[then(regex = r#"player (\d+) has (\d+) scrap and (\d+) cells and (\d+) components"#)]
async fn stock_is_components(
    w: &mut GameWorld,
    player: u8,
    scrap: u16,
    cells: u16,
    components: u16,
) {
    let p = stock_of(w, player);
    assert_eq!(p.scrap, scrap, "scrap stock");
    assert_eq!(p.cells, cells, "cells stock");
    assert_eq!(p.components, components, "components stock");
}

fn stock_of(w: &GameWorld, player: u8) -> &rustlands_core::game::Player {
    w.game
        .as_ref()
        .unwrap()
        .players
        .iter()
        .find(|p| p.id == player)
        .unwrap()
}

#[then(regex = r#"player (\d+)'s town lists "([^"]+?)""#)]
async fn town_lists(w: &mut GameWorld, player: u8, expected: String) {
    let game = w.game.as_ref().unwrap();
    let t = game.towns.iter().find(|t| t.owner == player).unwrap();
    assert_eq!(t.buildings.join(", "), expected);
}

// The town's building list is `&'static str`, so a scenario that pre-builds
// leaks its names: one per running scenario, which the test process outlives.
#[given(regex = r#"player (\d+)'s town already has the buildings "([^"]*)""#)]
async fn town_already_has(w: &mut GameWorld, player: u8, list: String) {
    let game = w.game.as_mut().unwrap();
    let t = game.towns.iter_mut().find(|t| t.owner == player).unwrap();
    t.buildings = list
        .split(", ")
        .map(|name| &*Box::leak(name.to_string().into_boxed_str()))
        .collect();
}

#[then(regex = r#"player (\d+)'s town garrison reads "([^"]*)""#)]
async fn garrison_reads(w: &mut GameWorld, player: u8, expected: String) {
    let game = w.game.as_ref().unwrap();
    let t = game.towns.iter().find(|t| t.owner == player).unwrap();
    let got = t
        .garrison
        .iter()
        .map(|s| format!("{} {}", s.count, s.unit.kind))
        .collect::<Vec<_>>()
        .join("; ");
    assert_eq!(got, expected);
}

#[when("the turn passes to the other seat")]
async fn turn_passes(w: &mut GameWorld) {
    w.game
        .as_mut()
        .unwrap()
        .apply(Intent::EndTurn)
        .expect("the turn ends");
}

#[when("both players end their turns")]
async fn day_rolls_over(w: &mut GameWorld) {
    let game = w.game.as_mut().unwrap();
    game.apply(Intent::EndTurn).unwrap();
    game.apply(Intent::EndTurn).unwrap();
}

#[when(regex = r#"the day rolls over (\d+) times"#)]
async fn day_rolls_over_n(w: &mut GameWorld, n: u32) {
    let game = w.game.as_mut().unwrap();
    for _ in 0..n {
        game.apply(Intent::EndTurn).unwrap(); // one full cycle per day
        game.apply(Intent::EndTurn).unwrap();
    }
}

#[given(regex = r#"the town of player (\d+) has (\d+) ([a-z]+) available"#)]
async fn town_has_available(w: &mut GameWorld, player: u8, count: u16, kind: String) {
    let game = w.game.as_mut().unwrap();
    let t = game.towns.iter_mut().find(|t| t.owner == player).unwrap();
    t.add_to_pool(&kind, count);
}

#[then(regex = r#"the town of player (\d+) has (\d+) ([a-z]+) available"#)]
async fn town_available_is(w: &mut GameWorld, player: u8, count: u16, kind: String) {
    let game = w.game.as_ref().unwrap();
    let t = game.towns.iter().find(|t| t.owner == player).unwrap();
    let got = t
        .available
        .iter()
        .find(|s| s.unit.kind == kind)
        .map(|s| s.count)
        .unwrap_or(0);
    assert_eq!(got, count, "available {kind}");
}

#[then(regex = r#"player (\d+)'s town earns (\d+) cells a day"#)]
async fn income_is(w: &mut GameWorld, player: u8, income: u16) {
    let game = w.game.as_ref().unwrap();
    let t = game.towns.iter().find(|t| t.owner == player).unwrap();
    assert_eq!(rustlands_core::game::town_income(t), income);
}

// --- M4 bot ---

#[when(regex = r#"the bot plays player (\d+)'s turn"#)]
async fn bot_plays(w: &mut GameWorld, player: u8) {
    let events = rustlands_core::bot::play_turn(w.game.as_mut().unwrap(), player);
    w.last = Some(Ok(events));
}

// --- M21-T3: the bot's forge and the wilds' upgraded kinds ---

#[then(regex = r#"^the army of "([A-Za-z]+)" holds a ([a-z ]+) stack$"#)]
async fn army_holds_stack(w: &mut GameWorld, name: String, kind: String) {
    let m = w.game.as_ref().unwrap();
    let hero = m
        .players
        .iter()
        .filter_map(|p| p.first_hero())
        .find(|h| h.name == name)
        .expect("hero in the match");
    assert!(
        hero.army.iter().any(|s| s.unit.kind == kind && s.count > 0),
        "the army of {name} holds no {kind}: {:?}",
        hero.army
            .iter()
            .map(|s| (s.unit.kind, s.count))
            .collect::<Vec<_>>()
    );
}

#[then(regex = r#"^the army of "([A-Za-z]+)" does not hold a ([a-z ]+) stack$"#)]
async fn army_holds_no_stack(w: &mut GameWorld, name: String, kind: String) {
    let m = w.game.as_ref().unwrap();
    let hero = m
        .players
        .iter()
        .filter_map(|p| p.first_hero())
        .find(|h| h.name == name)
        .expect("hero in the match");
    assert!(
        !hero.army.iter().any(|s| s.unit.kind == kind && s.count > 0),
        "the army of {name} holds a {kind} it should not"
    );
}

#[then(regex = r"^player (\d+) does not hold (\d+) scrap$")]
async fn does_not_hold_scrap(w: &mut GameWorld, player: u8, scrap: u16) {
    let p = w
        .game
        .as_ref()
        .unwrap()
        .players
        .iter()
        .find(|p| p.id == player)
        .unwrap();
    assert!(
        p.scrap != scrap,
        "player {player} still holds exactly {scrap} scrap — nothing was spent"
    );
}

#[when("the standard seed is placed")]
async fn standard_seed(w: &mut GameWorld) {
    w.game.as_mut().unwrap().seed_standard();
}

#[then(regex = r"^the seeded neutrals include ([a-z ,]+)$")]
async fn neutrals_include(w: &mut GameWorld, list: String) {
    let m = w.game.as_ref().unwrap();
    for kind in list
        .split(',')
        .map(str::trim)
        .flat_map(|s| s.split(" and "))
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        assert!(
            m.neutrals.iter().any(|n| n.unit.kind == kind),
            "the seed carries no {kind}"
        );
    }
}

#[given(regex = r#"player (\d+) has built the ([a-z0-9_]+)"#)]
async fn has_built(w: &mut GameWorld, player: u8, building: String) {
    w.game
        .as_mut()
        .unwrap()
        .build(player, &building)
        .expect("test-setup build must succeed");
    // M11-T1: the setup helper flushes the queue like a real day would —
    // two EndTurns are one wrapped cycle, so the building lands built.
    let game = w.game.as_mut().unwrap();
    game.apply(Intent::EndTurn)
        .expect("setup rollover turn 1 must succeed");
    game.apply(Intent::EndTurn)
        .expect("setup rollover turn 2 must succeed");
}

#[then(regex = r#"player (\d+)'s town queue reads "([a-z_-]*)""#)]
async fn queue_reads(w: &mut GameWorld, player: u8, expected: String) {
    let game = w.game.as_ref().unwrap();
    let t = game.towns.iter().find(|t| t.owner == player).unwrap();
    let got = t.build_queue.map(|b| b.to_string());
    let want = if expected.is_empty() {
        None
    } else {
        Some(expected)
    };
    assert_eq!(got, want, "town build queue");
}

#[then(regex = r#"an? (scrap|cells|components) pile of (\d+) stands on \((\d+),(\d+)\)"#)]
async fn pile_stands(w: &mut GameWorld, kind: String, amount: u16, x: u8, y: u8) {
    let game = w.game.as_ref().unwrap();
    let resource = match kind.as_str() {
        "scrap" => Resource::Scrap,
        "cells" => Resource::Cells,
        _ => Resource::Components,
    };
    assert!(game
        .piles
        .iter()
        .any(|p| p.resource == resource && p.amount == amount && p.pos.x == x && p.pos.y == y));
}

#[then(regex = r#"the raiders still stand on \((\d+),(\d+)\)"#)]
async fn raiders_stand(w: &mut GameWorld, x: u8, y: u8) {
    let game = w.game.as_ref().unwrap();
    assert!(game
        .neutrals
        .iter()
        .any(|n| n.count > 0 && n.pos.x == x && n.pos.y == y));
}

#[then(regex = r#"player (\d+)'s town garrison holds (\d+) raiders?"#)]
async fn garrison_holds(w: &mut GameWorld, player: u8, count: u16) {
    let game = w.game.as_ref().unwrap();
    let t = game.towns.iter().find(|t| t.owner == player).unwrap();
    // Count raiders only: the bot may leave OTHER kinds in the garrison.
    let held: u16 = t
        .garrison
        .iter()
        .filter(|s| s.unit.kind == "raiders")
        .map(|s| s.count)
        .sum();
    assert_eq!(held, count, "the garrison must hold raiders specifically");
}

// --- M5 hero progression ---

#[given(regex = r#"the attacker hero stands on (\d+) attack, (\d+) defense and (\d+) power"#)]
async fn attacker_hero_stats(w: &mut GameWorld, atk: u16, def: u16, power: u16) {
    w.battle
        .as_mut()
        .unwrap()
        .set_hero_stats(0, i32::from(atk), i32::from(def), i32::from(power))
        .expect("side 0 is a valid battle side");
}

#[given(regex = r#"the defender hero stands on (\d+) attack, (\d+) defense and (\d+) power"#)]
async fn defender_hero_stats(w: &mut GameWorld, atk: u16, def: u16, power: u16) {
    w.battle
        .as_mut()
        .unwrap()
        .set_hero_stats(1, i32::from(atk), i32::from(def), i32::from(power))
        .expect("side 1 is a valid battle side");
}

#[given(regex = r#"the attacker hero casts with (\d+) power"#)]
async fn attacker_hero_power(w: &mut GameWorld, power: u16) {
    w.battle
        .as_mut()
        .unwrap()
        .set_hero_stats(0, 0, 0, i32::from(power))
        .expect("side 0 is a valid battle side");
}

#[when(regex = r#"the attacker's stats are set on side (\d+)"#)]
async fn set_stats_on_side(w: &mut GameWorld, side: u8) {
    w.battle_last = Some(w.battle.as_mut().unwrap().set_hero_stats(side, 2, 2, 2));
}

#[then(regex = r#"the ([^"]+?) stand on (\d+) hp"#)]
async fn stack_hp_core(w: &mut GameWorld, kind: String, hp: u64) {
    let b = w.battle.as_ref().unwrap();
    let got = b
        .stacks
        .iter()
        .find(|s| s.unit.kind == kind && s.count > 0)
        .map(|s| s.pool)
        .expect("live stack");
    assert_eq!(got, hp, "the {kind} stack's hit points");
}

#[given(regex = r#"hero "([^"]+?)" of player (\d+) is on (\d+) XP"#)]
async fn hero_on_xp(w: &mut GameWorld, name: String, _player: u8, xp: u64) {
    let game = w.game.as_mut().unwrap();
    let hero = game
        .players
        .iter_mut()
        .find(|p| p.first_hero().map(|h| h.name == name).unwrap_or(false))
        .and_then(|p| p.first_hero_mut())
        .expect("hero in the match");
    hero.xp = xp;
}

#[when(regex = r#"the aftermath awards player (\d+)'s hero for (\d+) dead hit points"#)]
async fn award_xp(w: &mut GameWorld, player: u8, pool: u64) {
    let game = w.game.as_mut().unwrap();
    w.last = Some(Ok(game.award_xp(player, pool)));
}

// --- M17-T1: primary stats ---

#[given(regex = r#"hero "([^"]+?)" of player (\d+) stands on (\d+) knowledge"#)]
async fn hero_knowledge(w: &mut GameWorld, name: String, _player: u8, knowledge: u8) {
    let game = w.game.as_mut().unwrap();
    let hero = game
        .players
        .iter_mut()
        .find(|p| p.first_hero().map(|h| h.name == name).unwrap_or(false))
        .and_then(|p| p.first_hero_mut())
        .expect("hero in the match");
    hero.knowledge = knowledge;
}

#[given(regex = r#"hero "([^"]+?)" of player (\d+) has spent all its mana"#)]
async fn hero_spends_all_mana(w: &mut GameWorld, name: String, _player: u8) {
    let game = w.game.as_mut().unwrap();
    let hero = game
        .players
        .iter_mut()
        .find(|p| p.first_hero().map(|h| h.name == name).unwrap_or(false))
        .and_then(|p| p.first_hero_mut())
        .expect("hero in the match");
    hero.mana = 0;
}

#[then(regex = r#""([^"]+?)" has a spell-point cap of (\d+)"#)]
async fn hero_mana_cap(w: &mut GameWorld, name: String, cap: u16) {
    let game = w.game.as_ref().unwrap();
    let hero = game
        .players
        .iter()
        .filter_map(|p| p.first_hero())
        .find(|h| h.name == name)
        .expect("hero in the match");
    assert_eq!(hero.mana_max(), cap, "{name}'s spell-point cap");
}

#[then(regex = r#""([^"]+?)" stands on (\d+) mana"#)]
async fn hero_mana_is(w: &mut GameWorld, name: String, mana: u16) {
    let game = w.game.as_ref().unwrap();
    let hero = game
        .players
        .iter()
        .filter_map(|p| p.first_hero())
        .find(|h| h.name == name)
        .expect("hero in the match");
    assert_eq!(hero.mana, mana, "{name}'s spell points");
}

#[then(regex = r#""([^"]+?)" stands on (\d+) attack and (\d+) defense"#)]
async fn hero_stats_are(w: &mut GameWorld, name: String, atk: u8, def: u8) {
    let game = w.game.as_ref().unwrap();
    let hero = game
        .players
        .iter()
        .filter_map(|p| p.first_hero())
        .find(|h| h.name == name)
        .expect("hero in the match");
    assert_eq!(
        (hero.attack, hero.defense),
        (atk, def),
        "{name}'s primary stats"
    );
}

// --- M17-T2: the level-up choice ---

fn stat_named(name: &str) -> rustlands_core::game::Stat {
    use rustlands_core::game::Stat;
    match name {
        "attack" => Stat::Attack,
        "defense" => Stat::Defense,
        "power" => Stat::Power,
        "knowledge" => Stat::Knowledge,
        other => panic!("no such stat {other}"),
    }
}

fn offer_stat(name: &str) -> rustlands_core::game::Offer {
    rustlands_core::game::Offer::Stat {
        stat: stat_named(name),
    }
}

fn skill_named(name: &str) -> rustlands_core::game::SkillKind {
    use rustlands_core::game::SkillKind;
    match name {
        "logistics" => SkillKind::Logistics,
        "pathfinding" => SkillKind::Pathfinding,
        "scouting" => SkillKind::Scouting,
        "mysticism" => SkillKind::Mysticism,
        other => panic!("no such skill {other}"),
    }
}

fn hero_named<'a>(
    game: &'a rustlands_core::game::Match,
    name: &str,
) -> &'a rustlands_core::game::Hero {
    game.players
        .iter()
        .filter_map(|p| p.first_hero())
        .find(|h| h.name == name)
        .expect("hero in the match")
}

#[given(
    regex = r#"hero "([^"]+?)" of player (\d+) has a pending level-up offering (\w+) and (\w+)$"#
)]
async fn hero_pending_offer(w: &mut GameWorld, name: String, _player: u8, a: String, b: String) {
    let game = w.game.as_mut().unwrap();
    let hero = game
        .players
        .iter_mut()
        .find(|p| p.first_hero().map(|h| h.name == name).unwrap_or(false))
        .and_then(|p| p.first_hero_mut())
        .expect("hero in the match");
    hero.pending.push(rustlands_core::game::LevelUpOffer {
        level: hero.level + 1,
        options: [offer_stat(&a), offer_stat(&b)],
    });
}

/// M17-T3: an offer whose second option is a skill rank.
#[given(
    regex = r#"hero "([^"]+?)" of player (\d+) has a pending level-up offering (\w+) and the skill (\w+) at rank (\d+)$"#
)]
async fn hero_pending_skill_offer(
    w: &mut GameWorld,
    name: String,
    _player: u8,
    a: String,
    skill: String,
    rank: u8,
) {
    let game = w.game.as_mut().unwrap();
    let hero = game
        .players
        .iter_mut()
        .find(|p| p.first_hero().map(|h| h.name == name).unwrap_or(false))
        .and_then(|p| p.first_hero_mut())
        .expect("hero in the match");
    hero.pending.push(rustlands_core::game::LevelUpOffer {
        level: hero.level + 1,
        options: [
            offer_stat(&a),
            rustlands_core::game::Offer::Skill {
                skill: skill_named(&skill),
                rank,
            },
        ],
    });
}

#[then(regex = r#""([^"]+?)" has a pending level-up with (\d+) options"#)]
async fn hero_has_offer(w: &mut GameWorld, name: String, count: usize) {
    let hero = hero_named(w.game.as_ref().unwrap(), &name);
    let got = hero.pending.first().map(|o| o.options.len()).unwrap_or(0);
    assert_eq!(got, count, "{name} must be holding a level-up offer");
}

#[then(regex = r#""([^"]+?)" still stands on (\d+) attack and (\d+) defense"#)]
async fn hero_stats_unchanged(w: &mut GameWorld, name: String, atk: u8, def: u8) {
    let hero = hero_named(w.game.as_ref().unwrap(), &name);
    assert_eq!(
        (hero.attack, hero.defense),
        (atk, def),
        "{name}'s stats must not move before the pick"
    );
}

#[then(regex = r#""([^"]+?)"'s pending options read "([^"]+)" and "([^"]+)""#)]
async fn hero_offer_reads(w: &mut GameWorld, name: String, a: String, b: String) {
    let hero = hero_named(w.game.as_ref().unwrap(), &name);
    let offer = hero.pending.first().expect("a pending offer");
    assert_eq!(
        [offer.options[0], offer.options[1]],
        [offer_stat(&a), offer_stat(&b)],
        "{name}'s offered pair"
    );
}

/// M17-T3: the skill half of the pool — one level-up in three offers one.
#[then(regex = r#""([^"]+?)"'s pending options read "([^"]+)" and the skill (\w+) at rank (\d+)"#)]
async fn hero_offer_reads_skill(
    w: &mut GameWorld,
    name: String,
    a: String,
    skill: String,
    rank: u8,
) {
    let hero = hero_named(w.game.as_ref().unwrap(), &name);
    let offer = hero.pending.first().expect("a pending offer");
    assert_eq!(
        [offer.options[0], offer.options[1]],
        [
            offer_stat(&a),
            rustlands_core::game::Offer::Skill {
                skill: skill_named(&skill),
                rank,
            }
        ],
        "{name}'s offered pair"
    );
}

/// M17-T3: every skill maxed leaves the pool with stats alone.
#[then(regex = r#""([^"]+?)"'s pending options are both stats"#)]
async fn hero_offer_both_stats(w: &mut GameWorld, name: String) {
    let hero = hero_named(w.game.as_ref().unwrap(), &name);
    let offer = hero.pending.first().expect("a pending offer");
    assert!(
        offer
            .options
            .iter()
            .all(|o| matches!(o, rustlands_core::game::Offer::Stat { .. })),
        "{name} was offered a skill it has maxed out: {:?}",
        offer.options
    );
}

#[then(regex = r#""([^"]+?)" has no pending level-up"#)]
async fn hero_no_offer(w: &mut GameWorld, name: String) {
    let hero = hero_named(w.game.as_ref().unwrap(), &name);
    assert!(
        hero.pending.is_empty(),
        "{name} still holds {} offer(s)",
        hero.pending.len()
    );
}

#[when(regex = r#"player (\d+) picks option (\d+)"#)]
async fn pick_levelup(w: &mut GameWorld, _player: u8, pick: u8) {
    let game = w.game.as_mut().unwrap();
    w.last = Some(game.apply(Intent::ChooseLevelUp { pick }));
}

#[then(regex = r#"the level-up event grants "([^"]+)""#)]
async fn levelup_event(w: &mut GameWorld, stat: String) {
    let events = w
        .last
        .as_ref()
        .expect("a resolved intent")
        .as_ref()
        .expect("the pick must succeed");
    let want = offer_stat(&stat);
    let granted = events.iter().any(|e| {
        matches!(
            e,
            rustlands_core::game::Event::LevelUpChosen { offer, .. } if *offer == want
        )
    });
    assert!(granted, "no LevelUpChosen event granted {stat}");
}

#[then(regex = r#""([^"]+?)" reads level (\d+) on (\d+) XP"#)]
async fn hero_level_xp(w: &mut GameWorld, name: String, level: u16, xp: u64) {
    let game = w.game.as_ref().unwrap();
    let hero = game
        .players
        .iter()
        .filter_map(|p| p.first_hero())
        .find(|h| h.name == name)
        .expect("hero in the match");
    assert_eq!(hero.level, level, "{name}'s level");
    assert_eq!(hero.xp, xp, "{name}'s XP");
}

#[then(regex = r#"the level-up event names "([^"]+?)" at level (\d+)"#)]
async fn level_up_event(w: &mut GameWorld, name: String, level: u16) {
    let events = w.last.as_ref().unwrap().as_ref().unwrap();
    assert!(events.iter().any(|e| matches!(
        e,
        Event::HeroLeveledUp { hero, level: lvl } if hero == &name && *lvl == level
    )));
}

// --- M17-T3: secondary skills ---

#[given(regex = r#"hero "([^"]+?)" of player (\d+) has (\w+) rank (\d+)"#)]
async fn hero_skill_rank(w: &mut GameWorld, name: String, _player: u8, skill: String, rank: u8) {
    let game = w.game.as_mut().unwrap();
    let hero = game
        .players
        .iter_mut()
        .find(|p| p.first_hero().map(|h| h.name == name).unwrap_or(false))
        .and_then(|p| p.first_hero_mut())
        .expect("hero in the match");
    let kind = skill_named(&skill);
    hero.skills.retain(|s| s.kind != kind);
    hero.skills.push(rustlands_core::game::Skill { kind, rank });
}

#[given(regex = r#"hero "([^"]+?)" of player (\d+) has every skill at rank (\d+)"#)]
async fn hero_all_skills(w: &mut GameWorld, name: String, _player: u8, rank: u8) {
    let game = w.game.as_mut().unwrap();
    let hero = game
        .players
        .iter_mut()
        .find(|p| p.first_hero().map(|h| h.name == name).unwrap_or(false))
        .and_then(|p| p.first_hero_mut())
        .expect("hero in the match");
    hero.skills = rustlands_core::game::ALL_SKILLS
        .iter()
        .map(|kind| rustlands_core::game::Skill { kind: *kind, rank })
        .collect();
}

#[then(regex = r#""([^"]+?)" has (\w+) at rank (\d+)"#)]
async fn hero_skill_is(w: &mut GameWorld, name: String, skill: String, rank: u8) {
    let hero = hero_named(w.game.as_ref().unwrap(), &name);
    assert_eq!(
        hero.skill_rank(skill_named(&skill)),
        rank,
        "{name}'s {skill} rank"
    );
}

// --- M18-T1: artefacts ---

fn artifact_named(name: &str) -> rustlands_core::game::ArtifactKind {
    use rustlands_core::game::ArtifactKind;
    match name {
        "swift boots" => ArtifactKind::SwiftBoots,
        "oiled blade" => ArtifactKind::OiledBlade,
        "charged cell" => ArtifactKind::ChargedCell,
        other => panic!("no such artefact {other}"),
    }
}

#[given(regex = r#"an artefact "([^"]+?)" on \((\d+),(\d+)\)"#)]
async fn place_artifact(w: &mut GameWorld, name: String, x: u8, y: u8) {
    w.game
        .as_mut()
        .unwrap()
        .place_artifact(artifact_named(&name), Pos { x, y });
}

#[given(regex = r#"hero "([^"]+?)" of player (\d+) carries "([^"]+?)""#)]
async fn hero_carries(w: &mut GameWorld, name: String, _player: u8, artifact: String) {
    assert!(
        w.game
            .as_mut()
            .unwrap()
            .hero_mut(&name)
            .take(artifact_named(&artifact)),
        "the bag must accept one artefact"
    );
}

#[given(regex = r#"hero "([^"]+?)" of player (\d+) carrying (\d+) artefacts"#)]
async fn hero_carries_n(w: &mut GameWorld, name: String, _player: u8, count: usize) {
    let hero = w.game.as_mut().unwrap().hero_mut(&name);
    for i in 0..count {
        let kind = rustlands_core::game::ALL_ARTIFACTS[i % 3];
        assert!(hero.take(kind), "the bag must accept {count} artefacts");
    }
}

#[then(regex = r#""([^"]+?)" carries "([^"]+?)""#)]
async fn hero_carries_is(w: &mut GameWorld, name: String, artifact: String) {
    let hero = w.game.as_ref().unwrap().hero(&name);
    assert!(
        hero.carries(artifact_named(&artifact)),
        "{name} must carry {artifact}, carries {:?}",
        hero.artifacts
    );
}

#[then(regex = r#""([^"]+?)" carries (\d+) artefacts"#)]
async fn hero_bag_size(w: &mut GameWorld, name: String, count: usize) {
    let hero = w.game.as_ref().unwrap().hero(&name);
    assert_eq!(hero.artifacts.len(), count, "{name}'s bag");
}

#[then(regex = r#"the artefact at \((\d+),(\d+)\) is gone"#)]
async fn artifact_gone(w: &mut GameWorld, x: u8, y: u8) {
    let game = w.game.as_ref().unwrap();
    assert!(
        !game.artifacts.iter().any(|a| a.pos == Pos { x, y }),
        "an artefact still lies on ({x},{y})"
    );
}

#[then(regex = r#"the artefact at \((\d+),(\d+)\) stands there"#)]
async fn artifact_stands(w: &mut GameWorld, x: u8, y: u8) {
    let game = w.game.as_ref().unwrap();
    assert!(
        game.artifacts.iter().any(|a| a.pos == Pos { x, y }),
        "the artefact on ({x},{y}) was swallowed"
    );
}

#[then(regex = r"the view sends an artefact on \((\d+),(\d+)\)")]
async fn view_lists_artifact(w: &mut GameWorld, x: u8, y: u8) {
    let v = w.last_view.as_ref().expect("a built view");
    assert!(
        v.artifacts.iter().any(|a| a.pos == Pos { x, y }),
        "no artefact on ({x},{y}) in the view: {:?}",
        v.artifacts
    );
}

#[then(regex = r"the view sends no artefact on \((\d+),(\d+)\)")]
async fn view_withholds_artifact(w: &mut GameWorld, x: u8, y: u8) {
    let v = w.last_view.as_ref().expect("a built view");
    assert!(
        !v.artifacts.iter().any(|a| a.pos == Pos { x, y }),
        "the artefact on ({x},{y}) leaked into the view: {:?}",
        v.artifacts
    );
}

#[then(regex = r"player (\d+)'s hero carries no artefacts in the view")]
async fn hero_artifacts_withheld(w: &mut GameWorld, player: u8) {
    let v = w.last_view.as_ref().expect("a built view");
    let hero = v
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.hero.as_ref())
        .expect("the other hero is in sight");
    assert!(
        hero.artifacts.is_empty(),
        "player {player}'s bag leaked: {:?}",
        hero.artifacts
    );
}

// --- M18-T2: what the artefacts add up to ---

#[then(regex = r#""([^"]+?)"'s battle stats read (\d+) attack, (\d+) defense and (\d+) power"#)]
async fn hero_battle_stats(w: &mut GameWorld, name: String, atk: i32, def: i32, power: i32) {
    let hero = hero_named(w.game.as_ref().unwrap(), &name);
    assert_eq!(
        hero.battle_stats(),
        (atk, def, power),
        "{name}'s seeded battle stats"
    );
}

// --- M5 terrain ---

#[given(regex = r#"a rough tile at \((\d+),(\d+)\)"#)]
async fn rough_tile(w: &mut GameWorld, x: u8, y: u8) {
    w.game
        .as_mut()
        .unwrap()
        .place_terrain(x, y, rustlands_core::game::Terrain::Rough)
        .expect("in-bounds terrain");
}

#[given(regex = r#"a road tile at \((\d+),(\d+)\)"#)]
async fn road_tile(w: &mut GameWorld, x: u8, y: u8) {
    w.game
        .as_mut()
        .unwrap()
        .place_terrain(x, y, rustlands_core::game::Terrain::Road)
        .expect("in-bounds terrain");
}

#[given(regex = r#"a blocked tile at \((\d+),(\d+)\)"#)]
async fn blocked_tile(w: &mut GameWorld, x: u8, y: u8) {
    w.game
        .as_mut()
        .unwrap()
        .place_terrain(x, y, rustlands_core::game::Terrain::Blocked)
        .expect("in-bounds terrain");
}

#[when(regex = r"the view for player (\d+) is built")]
async fn build_view(w: &mut GameWorld, player: u8) {
    let v = w.game.as_ref().unwrap().view_for("t", 60, player);
    w.last_view = Some(v);
}

#[then(regex = r#"the view's terrain encodes (\d+) rough and (\d+) blocked tile"#)]
async fn view_terrain_counts(w: &mut GameWorld, rough: usize, blocked: usize) {
    let terrain = w
        .last_view
        .as_ref()
        .expect("a built view")
        .terrain
        .clone()
        .expect("terrain in the view");
    assert_eq!(
        terrain.matches('=').count(),
        rough,
        "rough tiles in the view"
    );
    assert_eq!(
        terrain.matches('x').count(),
        blocked,
        "blocked tiles in the view"
    );
}

// --- T43 exact rejects ---

#[then(
    regex = r#"the (move|walk|shoot|strike|build|recruit|empower|transfer|cast|hire|stat seeding|pick) is rejected with ([A-Za-z]+)"#
)]
async fn exact_reject(w: &mut GameWorld, action: String, want: String) {
    let got = match action.as_str() {
        "move" => format!("{:?}", w.last.as_ref().unwrap().as_ref().unwrap_err()),
        "pick" => format!("{:?}", w.last.as_ref().unwrap().as_ref().unwrap_err()),
        "walk" | "shoot" | "strike" | "empower" | "cast" | "stat seeding" => {
            format!(
                "{:?}",
                w.battle_last.as_ref().unwrap().as_ref().unwrap_err()
            )
        }
        "build" => format!("{:?}", w.last_build.as_ref().unwrap().as_ref().unwrap_err()),
        "recruit" => format!(
            "{:?}",
            w.last_recruit.as_ref().unwrap().as_ref().unwrap_err()
        ),
        "hire" => format!("{:?}", w.last_hire.as_ref().unwrap().as_ref().unwrap_err()),
        "transfer" => format!(
            "{:?}",
            w.last_transfer.as_ref().unwrap().as_ref().unwrap_err()
        ),
        other => panic!("no such action {other}"),
    };
    assert_eq!(got, want, "wrong reject for {action}");
}

#[when(regex = r#"a blocked tile is attempted at \((\d+),(\d+)\)"#)]
async fn out_of_bounds_tile(w: &mut GameWorld, x: u8, y: u8) {
    w.last_build = Some(w.game.as_mut().unwrap().place_terrain(
        x,
        y,
        rustlands_core::game::Terrain::Blocked,
    ));
}

#[then(regex = r#"the placement is rejected with ([A-Za-z]+)"#)]
async fn placement_rejected(w: &mut GameWorld, want: String) {
    let got = format!("{:?}", w.last_build.as_ref().unwrap().as_ref().unwrap_err());
    assert_eq!(got, want, "wrong placement reject");
}

#[then(regex = r#"player (\d+)'s town garrison holds "([^"]+?)""#)]
async fn garrison_holds_string(w: &mut GameWorld, player: u8, expected: String) {
    let game = w.game.as_ref().unwrap();
    let t = game.towns.iter().find(|t| t.owner == player).unwrap();
    let got: String = t
        .garrison
        .iter()
        .map(|s| format!("{} {}", s.count, s.unit.kind))
        .collect::<Vec<_>>()
        .join(", ");
    assert_eq!(got, expected, "the garrison contents differ");
}

// --- T43 endings over the wire ---

#[when(regex = r#"the aftermath slays player (\d+)'s hero"#)]
async fn aftermath_slays(w: &mut GameWorld, player: u8) {
    let game = w.game.as_mut().unwrap();
    w.last = Some(Ok(game.kill_hero(player)));
}

#[then(regex = r#"the match is over with player (\d+) the winner"#)]
async fn match_winner(w: &mut GameWorld, player: u8) {
    assert_eq!(w.game.as_ref().unwrap().winner, Some(player));
}

#[then(regex = r#"then player (\d+) is eliminated"#)]
async fn eliminated_check(w: &mut GameWorld, player: u8) {
    let game = w.game.as_ref().unwrap();
    let p = game.players.iter().find(|p| p.id == player).unwrap();
    assert!(!p.alive, "an eliminated player must not be alive");
    // The hero and every board trace of the loser go with the match's end.
    assert!(
        p.heroes.is_empty(),
        "an eliminated player must have no hero"
    );
}

// --- M12-T1 hero spells ---

#[given(regex = r#"the attacker has (\d+) mana"#)]
async fn attacker_mana(w: &mut GameWorld, mana: u16) {
    w.battle
        .as_mut()
        .unwrap()
        // M19-T2: a fixture pool bigger than a level-1 cap needs headroom.
        .set_mana(0, mana, mana.max(rustlands_core::game::mana_max(1)))
        .expect("side 0 is a valid battle side");
}

#[given(regex = r#"the defender has (\d+) mana"#)]
async fn defender_mana(w: &mut GameWorld, mana: u16) {
    // M19-T1: a defender hero with a pool brings the starter book with it.
    let book = [
        rustlands_core::game::SpellKind::StaticBurst,
        rustlands_core::game::SpellKind::Overcharge,
    ];
    let b = w.battle.as_mut().unwrap();
    b.set_mana(1, mana, mana.max(rustlands_core::game::mana_max(1)))
        .expect("side 1 is a valid battle side");
    b.set_spells(1, &book)
        .expect("side 1 is a valid battle side");
}

#[when("the defender side plays its turns")]
async fn defender_plays(w: &mut GameWorld) {
    w.battle.as_mut().unwrap().play_side_turns(1);
}

#[when(regex = r#"the (attacker|defender) casts (\w+) at \((\d+),(\d+)\)"#)]
async fn cast_spell(w: &mut GameWorld, side: String, spell: String, col: u8, row: u8) {
    let side = if side == "attacker" { 0u8 } else { 1u8 };
    w.battle_last = Some(w.battle.as_mut().unwrap().cast_spell(
        side,
        &spell,
        rustlands_core::battle::Hex { col, row },
    ));
}

/// M19-T2: the all-side spells aim at no stack — the hex is ignored.
#[when(regex = r"the (attacker|defender) casts (\w+)$")]
async fn cast_spell_all(w: &mut GameWorld, side: String, spell: String) {
    let side = if side == "attacker" { 0u8 } else { 1u8 };
    w.battle_last = Some(w.battle.as_mut().unwrap().cast_spell(
        side,
        &spell,
        rustlands_core::battle::Hex { col: 0, row: 0 },
    ));
}

#[given(regex = r"the (\w+) start the battle on (\d+) hp")]
async fn stack_starts_wounded(w: &mut GameWorld, kind: String, hp: u64) {
    let b = w.battle.as_mut().unwrap();
    let s = b
        .stacks
        .iter_mut()
        .find(|s| s.unit.kind == kind && s.count > 0)
        .unwrap_or_else(|| panic!("no live {kind} stack"));
    s.pool = hp;
    s.count = s.pool.div_ceil(s.unit.hp as u64) as u16;
}

// --- M19-T3 the mage guild ---

#[when(regex = r"player (\d+)'s hero visits its own town")]
async fn hero_visits_town(w: &mut GameWorld, player: u8) {
    let game = w.game.as_mut().unwrap();
    let town = game
        .towns
        .iter()
        .find(|t| t.owner == player)
        .expect("the seat owns a town")
        .pos;
    let name = game
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.first_hero())
        .expect("the seat fields a hero")
        .name
        .clone();
    if game.hero(&name).pos != town {
        // Walk out and back so the WALK hook fires like a real visit.
        let away = Pos {
            x: town.x + 1,
            y: town.y,
        };
        game.apply(Intent::Move {
            hero: name.clone(),
            dest: away,
        })
        .expect("a step out of town must be legal");
        game.apply(Intent::Move {
            hero: name,
            dest: town,
        })
        .expect("walking home must be legal");
        return;
    }
    // Already home: the day cycle is the other teacher.
    game.apply(Intent::EndTurn).expect("end turn");
    game.apply(Intent::EndTurn).expect("end turn");
}

#[then(regex = r"the attacker has (\d+) mana left")]
async fn attacker_mana_left(w: &mut GameWorld, mana: u16) {
    assert_eq!(w.battle.as_ref().unwrap().mana[0], mana, "attacker mana");
}

// --- M19-T1 the book ---

fn book_of(w: &GameWorld, player: u8) -> Vec<String> {
    let game = w.game.as_ref().expect("a match");
    let hero = game
        .players
        .iter()
        .find(|p| p.id == player)
        .unwrap()
        .first_hero()
        .expect("the seat fields a hero");
    hero.spells
        .iter()
        .map(|k| rustlands_core::game::spell_spec(*k).name.to_string())
        .collect()
}

#[then(regex = r#"player (\d+)'s hero knows the spells "([^"]+?)""#)]
async fn hero_knows_exactly(w: &mut GameWorld, player: u8, list: String) {
    let expected: Vec<&str> = list.split(", ").collect();
    assert_eq!(book_of(w, player), expected, "player {player}'s book");
}

#[then(regex = r"player (\d+)'s hero knows (\d+) spells")]
async fn hero_knows_count(w: &mut GameWorld, player: u8, count: usize) {
    assert_eq!(book_of(w, player).len(), count, "player {player}'s book");
}

// --- M19-T4 adventure magic ---

/// Seeds one map spell in the hero's book (`player N's hero knows far_sight`).
#[given(regex = r"player (\d+)'s hero knows ([a-z_]+)$")]
async fn hero_knows_one(w: &mut GameWorld, player: u8, spell: String) {
    let kind = rustlands_core::game::spell_by_name(&spell).expect("a spell of the table");
    let game = w.game.as_mut().unwrap();
    game.players
        .iter_mut()
        .find(|p| p.id == player)
        .and_then(|p| p.first_hero_mut())
        .expect("the seat fields a hero")
        .learn_spell(kind);
}

#[given(regex = r"player (\d+)'s hero has walked away from its town")]
async fn hero_walks_away(w: &mut GameWorld, player: u8) {
    let game = w.game.as_mut().unwrap();
    let town = game
        .towns
        .iter()
        .find(|t| t.owner == player)
        .expect("the seat owns a town")
        .pos;
    let name = game
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.first_hero())
        .expect("the seat fields a hero")
        .name
        .clone();
    game.apply(Intent::Move {
        hero: name,
        dest: Pos {
            x: town.x + 3,
            y: town.y,
        },
    })
    .expect("a three-tile walk off the town must be legal");
}

#[when(regex = r"player (\d+) casts ([a-z_]+)$")]
async fn adventure_cast(w: &mut GameWorld, _player: u8, spell: String) {
    let res = w.game.as_mut().unwrap().apply(Intent::CastAdventure {
        spell,
        target: None,
    });
    w.last = Some(res);
}

#[when(regex = r"player (\d+) casts ([a-z_]+) at \((\d+),(\d+)\)$")]
async fn adventure_cast_at(w: &mut GameWorld, _player: u8, spell: String, x: u8, y: u8) {
    let res = w.game.as_mut().unwrap().apply(Intent::CastAdventure {
        spell,
        target: Some(Pos { x, y }),
    });
    w.last = Some(res);
}

#[then(regex = r"player (\d+)'s hero stands on its own town tile$")]
async fn hero_stands_home(w: &mut GameWorld, player: u8) {
    let game = w.game.as_ref().unwrap();
    let town = game
        .towns
        .iter()
        .find(|t| t.owner == player)
        .expect("the seat owns a town")
        .pos;
    let hero = game
        .players
        .iter()
        .find(|p| p.id == player)
        .and_then(|p| p.first_hero())
        .expect("the seat fields a hero");
    assert_eq!(hero.pos, town, "the hero is not standing in its town");
}

#[then(regex = r"the adventure cast is rejected with ([A-Za-z]+)$")]
async fn adventure_rejected(w: &mut GameWorld, want: String) {
    let got = format!("{:?}", w.last.as_ref().unwrap().as_ref().unwrap_err());
    assert_eq!(got, want, "wrong reject for the adventure cast");
}

/// `far_sight 3 tile, town_portal 10` — the snapshot's priced map spells.
#[then(regex = r#"player (\d+)'s map spells read "([^"]*?)""#)]
async fn map_spells_read(w: &mut GameWorld, player: u8, expected: String) {
    let v = w.last_view.as_ref().expect("a built view");
    let got: Vec<String> = v
        .adventure_spells
        .iter()
        .map(|s| format!("{} {}{}", s.name, s.cost, if s.tile { " tile" } else { "" }))
        .collect();
    assert_eq!(got.join(", "), expected, "player {player}'s map spells");
}

// --- M20-T1 the mines ---

fn resource_of(word: &str) -> rustlands_core::game::Resource {
    use rustlands_core::game::Resource;
    match word {
        "a scrap" | "scrap" => Resource::Scrap,
        "a cells" | "cells" => Resource::Cells,
        "a components" | "components" => Resource::Components,
        other => panic!("no such resource {other}"),
    }
}

#[given(regex = r"a (scrap|cells|components) mine of (\d+) stands at \((\d+),(\d+)\)$")]
async fn mine_stands(w: &mut GameWorld, resource: String, amount: u16, x: u8, y: u8) {
    let res = resource_of(&resource);
    w.game
        .as_mut()
        .unwrap()
        .place_mine(res, amount, Pos { x, y });
}

#[given(regex = r"a (scrap|cells|components) mine of (\d+) belongs to player (\d+)$")]
async fn mine_owned(w: &mut GameWorld, resource: String, amount: u16, player: u8) {
    let res = resource_of(&resource);
    let game = w.game.as_mut().unwrap();
    // A mine needs a tile: park it far from every walk this test makes.
    game.place_mine(res, amount, Pos { x: 3, y: 3 });
    let mine = game.mines.last_mut().unwrap();
    mine.owner = Some(player);
}

#[then(regex = r"the mine at \((\d+),(\d+)\) belongs to (player \d+|nobody)$")]
async fn mine_owner(w: &mut GameWorld, x: u8, y: u8, who: String) {
    let game = w.game.as_ref().unwrap();
    let mine = game
        .mines
        .iter()
        .find(|m| m.pos == Pos { x, y })
        .expect("a mine stands there");
    let want = if who == "nobody" {
        None
    } else {
        Some(who.replace("player ", "").parse::<u8>().unwrap())
    };
    assert_eq!(mine.owner, want, "the mine at ({x},{y})");
}

#[then(regex = r"player (\d+)'s mine income of (scrap|cells|components) reads (\d+)$")]
async fn mine_income_reads(w: &mut GameWorld, player: u8, resource: String, want: u16) {
    let game = w.game.as_ref().unwrap();
    let res = resource_of(&resource);
    assert_eq!(
        rustlands_core::game::mine_income(&game.mines, player, res),
        want,
        "player {player}'s {resource} income"
    );
}

#[then(regex = r"the view lists the mine at \((\d+),(\d+)\) and not the one at \((\d+),(\d+)\)$")]
async fn view_lists_mine_fog(w: &mut GameWorld, x: u8, y: u8, hx: u8, hy: u8) {
    let v = w.last_view.as_ref().expect("a built view");
    let has = |px: u8, py: u8| v.mines.iter().any(|m| m.pos == Pos { x: px, y: py });
    assert!(has(x, y), "the mine at ({x},{y}) must ride the view");
    assert!(!has(hx, hy), "the mine at ({hx},{hy}) is out of sight");
}

// --- M20-T2 the chests ---

#[given(regex = r"^a chest of (\d+) scrap or (\d+) xp stands at \((\d+),(\d+)\)$")]
async fn chest_stands(w: &mut GameWorld, scrap: u16, xp: u64, x: u8, y: u8) {
    w.game
        .as_mut()
        .unwrap()
        .place_chest(scrap, xp, Pos { x, y });
}

/// Walks the hero onto the chest so the pending question is the walk's own.
#[given(regex = r#"^"([^"]+?)" has found the chest at \((\d+),(\d+)\)$"#)]
async fn chest_found(w: &mut GameWorld, name: String, x: u8, y: u8) {
    let game = w.game.as_mut().unwrap();
    game.apply(Intent::Move {
        hero: name,
        dest: Pos { x, y },
    })
    .expect("a walk onto the chest must be legal");
}

#[when(regex = r"^player (\d+) picks the chest's option (\d+)$")]
async fn chest_pick(w: &mut GameWorld, _player: u8, pick: u8) {
    let res = w.game.as_mut().unwrap().apply(Intent::ChooseChest { pick });
    w.last = Some(res);
}

#[then(regex = r"^a chest is pending for player (\d+)$")]
async fn chest_pending(w: &mut GameWorld, player: u8) {
    let game = w.game.as_ref().unwrap();
    let p = game
        .pending_chest
        .unwrap_or_else(|| panic!("no chest is waiting for player {player}"));
    assert_eq!(p.player, player, "the chest belongs to another seat");
}

#[then(regex = r"^no chest is pending for player (\d+)$")]
async fn no_chest_pending(w: &mut GameWorld, _player: u8) {
    assert!(
        w.game.as_ref().unwrap().pending_chest.is_none(),
        "a chest is still waiting"
    );
}

#[then(regex = r#"^"([^"]+?)" is on (\d+) XP$"#)]
async fn hero_xp_then(w: &mut GameWorld, name: String, xp: u64) {
    let hero = hero_named(w.game.as_ref().unwrap(), &name);
    assert_eq!(hero.xp, xp, "{name}'s experience");
}

#[then(regex = r"^the chest pick is rejected with ([A-Za-z]+)$")]
async fn chest_rejected(w: &mut GameWorld, want: String) {
    let got = format!("{:?}", w.last.as_ref().unwrap().as_ref().unwrap_err());
    assert_eq!(got, want, "wrong reject for the chest pick");
}

// --- M20-T3 the guard posts ---

#[given(regex = r#"^a guard post of "([^"]+?)" stands at \((\d+),(\d+)\)$"#)]
async fn guard_post_stands(w: &mut GameWorld, army: String, x: u8, y: u8) {
    let stacks: Vec<rustlands_core::game::HeroStack> = army
        .split("; ")
        .map(|s| {
            let (count, kind) = s.split_once(' ').expect("a stack reads \"N kind\"");
            rustlands_core::game::HeroStack {
                unit: rustlands_core::battle::unit_kind(kind),
                count: count.parse().expect("a stack count"),
            }
        })
        .collect();
    w.game
        .as_mut()
        .unwrap()
        .place_guard_post(stacks, Pos { x, y });
}

/// M20-T3: two walls of blocked tiles above and below a pass, so a route
/// further east MUST cross the tile at `(x,y)`.
#[given(regex = r"^a walled corridor around \((\d+),(\d+)\)$")]
async fn walled_corridor(w: &mut GameWorld, x: u8, y: u8) {
    let game = w.game.as_mut().unwrap();
    // Both neighbouring rows, from the map's west edge to four tiles east of
    // the post: the hero's own row is the only way through.
    for wx in 0..=x + 3 {
        for dy in [y - 1, y + 1] {
            game.place_terrain(wx, dy, rustlands_core::game::Terrain::Blocked)
                .expect("in-bounds terrain");
        }
    }
}

#[given(regex = r"^the guard post at \((\d+),(\d+)\) is breached$")]
async fn guard_post_breached(w: &mut GameWorld, x: u8, y: u8) {
    assert!(
        w.game.as_mut().unwrap().breach_guard_post(Pos { x, y }),
        "the post at ({x},{y}) was already open"
    );
}

#[then(regex = r"^the guard post at \((\d+),(\d+)\) is breached$")]
async fn guard_post_is_breached(w: &mut GameWorld, x: u8, y: u8) {
    let game = w.game.as_ref().unwrap();
    let p = game
        .guard_posts
        .iter()
        .find(|p| p.pos == Pos { x, y })
        .expect("a post stands there");
    assert!(p.breached, "the post at ({x},{y}) still holds");
}

#[then(regex = r"^the encounter kind is a guard post$")]
async fn encounter_is_post(w: &mut GameWorld) {
    let evs = w
        .last
        .as_ref()
        .expect("a walk happened")
        .as_ref()
        .expect("the walk was accepted");
    assert!(
        evs.iter().any(|e| matches!(
            e,
            rustlands_core::game::Event::EncounterPending {
                kind: rustlands_core::game::EncounterKind::GuardPost,
                ..
            }
        )),
        "no guard-post encounter in {evs:?}"
    );
}

#[then(
    regex = r"^the view lists the guard post at \((\d+),(\d+)\) and not the one at \((\d+),(\d+)\)$"
)]
async fn view_lists_post_fog(w: &mut GameWorld, x: u8, y: u8, hx: u8, hy: u8) {
    let v = w.last_view.as_ref().expect("a built view");
    let has = |px: u8, py: u8| v.guard_posts.iter().any(|p| p.pos == Pos { x: px, y: py });
    assert!(has(x, y), "the post at ({x},{y}) must ride the view");
    assert!(!has(hx, hy), "the post at ({hx},{hy}) is out of sight");
}

// --- M21-T1 the upgrades ---

#[then(regex = r"^the upgrade of ([a-z ]+) is ([a-z ]+) and it is stronger$")]
async fn upgrade_is_stronger(_w: &mut GameWorld, kind: String, to: String) {
    let up = rustlands_core::game::unit_upgrade(&kind)
        .unwrap_or_else(|| panic!("{kind} has no upgrade"));
    assert_eq!(up.kind, to, "the upgrade table's name");
    let base = rustlands_core::battle::unit_kind(&kind);
    let power = |u: rustlands_core::game::Unit| {
        u32::from(u.hp) * u32::from(u.damage) + u32::from(u.attack) + u32::from(u.defense)
    };
    assert!(
        power(up) > power(base),
        "{kind} -> {to} is not stronger ({:?} vs {:?})",
        (base.hp, base.attack, base.defense, base.damage),
        (up.hp, up.attack, up.defense, up.damage)
    );
}

#[when(regex = r"^player (\d+) upgrades (\d+) ([a-z ]+)$")]
async fn upgrade_stack(w: &mut GameWorld, player: u8, count: u16, kind: String) {
    let res = w.game.as_mut().unwrap().upgrade(player, &kind, count);
    w.last = Some(res);
}

#[when(regex = r"^player (\d+) tries to upgrade (\d+) ([a-z ]+)$")]
async fn upgrade_stack_try(w: &mut GameWorld, player: u8, count: u16, kind: String) {
    let res = w.game.as_mut().unwrap().upgrade(player, &kind, count);
    w.last = Some(res);
}

#[then(regex = r"^the upgrade is rejected with ([A-Za-z]+)$")]
async fn upgrade_rejected(w: &mut GameWorld, want: String) {
    let got = format!("{:?}", w.last.as_ref().unwrap().as_ref().unwrap_err());
    assert_eq!(got, want, "wrong reject for the upgrade");
}

#[then(regex = r"player (\d+)'s hero does not know ([a-z_]+)$")]
async fn hero_does_not_know(w: &mut GameWorld, player: u8, spell: String) {
    let kind = rustlands_core::game::spell_by_name(&spell).expect("a spell of the table");
    let game = w.game.as_ref().unwrap();
    let hero = game
        .players
        .iter()
        .find(|p| p.id == player)
        .unwrap()
        .first_hero()
        .unwrap();
    assert!(!hero.knows(kind), "player {player} knows {spell}");
}

#[when(regex = r"player (\d+)'s hero learns (\w+) twice")]
async fn hero_learns_twice(w: &mut GameWorld, player: u8, spell: String) {
    let kind = rustlands_core::game::spell_by_name(&spell).expect("a spell of the table");
    let game = w.game.as_mut().unwrap();
    let hero = game
        .players
        .iter_mut()
        .find(|p| p.id == player)
        .unwrap()
        .first_hero_mut()
        .unwrap();
    hero.learn_spell(kind);
    hero.learn_spell(kind);
}

#[then(regex = r#"the (attacker|defender)'s spell list reads "([^"]*?)""#)]
async fn battle_book(w: &mut GameWorld, side: String, list: String) {
    let side = if side == "attacker" { 0u8 } else { 1u8 };
    let view = w.battle.as_ref().unwrap().view(side);
    let names: Vec<String> = view.your_spells.iter().map(|s| s.name.clone()).collect();
    let expected: Vec<&str> = if list.is_empty() {
        vec![]
    } else {
        list.split(", ").collect()
    };
    assert_eq!(names, expected, "side {side}'s book on the board");
}

#[then(regex = r#"player (\d+)'s hero view lists spells "([^"]+?)""#)]
async fn view_book(w: &mut GameWorld, player: u8, list: String) {
    let view = w.game.as_ref().unwrap().view_for("t", 60, player);
    let hero = view
        .players
        .iter()
        .find(|p| p.id == player)
        .unwrap()
        .hero
        .as_ref()
        .expect("your own hero is always in the view");
    let names: Vec<String> = hero
        .spells
        .iter()
        .map(|k| rustlands_core::game::spell_spec(*k).name.to_string())
        .collect();
    let expected: Vec<&str> = list.split(", ").collect();
    assert_eq!(names, expected, "player {player}'s own view");
}

#[then(regex = r"player (\d+)'s view of player (\d+)'s hero lists no spells")]
async fn view_book_hidden(w: &mut GameWorld, you: u8, player: u8) {
    let view = w.game.as_ref().unwrap().view_for("t", 60, you);
    let hero = view
        .players
        .iter()
        .find(|p| p.id == player)
        .unwrap()
        .hero
        .as_ref();
    if let Some(h) = hero {
        assert!(
            h.spells.is_empty(),
            "another seat's book leaked: {:?}",
            h.spells
        );
    }
}

#[then(regex = r#"the acting stack is still the (\w+)"#)]
async fn acting_stack_is(w: &mut GameWorld, kind: String) {
    let b = w.battle.as_ref().unwrap();
    let front = &b.stacks[b.queue[0]];
    assert_eq!(
        front.unit.kind, kind,
        "a cast must not spend the acting stack's turn"
    );
}

#[then(regex = r#"the (\w+) carry an attack bonus of (-?\d+)"#)]
async fn stack_atk_bonus(w: &mut GameWorld, kind: String, bonus: i32) {
    let b = w.battle.as_ref().unwrap();
    let s = b
        .stacks
        .iter()
        .find(|s| s.unit.kind == kind && s.count > 0)
        .unwrap_or_else(|| panic!("no live {kind} stack"));
    assert_eq!(s.atk_bonus, bonus, "{kind} attack bonus");
}

// --- M19-T2 the effects ---

#[then(regex = r#"the (\w+) carry a defense bonus of (-?\d+)"#)]
async fn stack_def_bonus(w: &mut GameWorld, kind: String, bonus: i32) {
    let b = w.battle.as_ref().unwrap();
    let s = b
        .stacks
        .iter()
        .find(|s| s.unit.kind == kind && s.count > 0)
        .unwrap_or_else(|| panic!("no live {kind} stack"));
    assert_eq!(s.def_bonus, bonus, "{kind} defense bonus");
}

#[given(regex = r#"the (attacker|defender) hero knows the spells "([^"]+?)""#)]
async fn side_knows(w: &mut GameWorld, side: String, list: String) {
    let side = if side == "attacker" { 0u8 } else { 1u8 };
    let book: Vec<rustlands_core::game::SpellKind> = list
        .split(", ")
        .map(|n| rustlands_core::game::spell_by_name(n).expect("a spell of the table"))
        .collect();
    w.battle
        .as_mut()
        .unwrap()
        .set_spells(side, &book)
        .expect("a valid battle side");
}

#[then(regex = r#"player (\d+)'s hero mana reads (\d+)"#)]
async fn hero_mana(w: &mut GameWorld, player: u8, mana: u16) {
    let game = w.game.as_ref().unwrap();
    let hero = game
        .players
        .iter()
        .find(|p| p.id == player)
        .unwrap()
        .first_hero()
        .unwrap();
    assert_eq!(hero.mana, mana, "hero mana");
}

#[then(regex = r#"player (\d+)'s hero mana max reads (\d+)"#)]
async fn hero_mana_max(w: &mut GameWorld, player: u8, max: u16) {
    let game = w.game.as_ref().unwrap();
    let hero = game
        .players
        .iter()
        .find(|p| p.id == player)
        .unwrap()
        .first_hero()
        .unwrap();
    assert_eq!(hero.mana_max(), max, "hero mana max");
}

#[when(regex = r#"player (\d+)'s hero is spent down to (\d+) mana"#)]
async fn hero_spent_mana(w: &mut GameWorld, player: u8, mana: u16) {
    w.game.as_mut().unwrap().set_mana(player, mana);
}

#[when(regex = r#"player (\d+)'s hero reaches (\d+) knowledge"#)]
async fn hero_reaches_knowledge(w: &mut GameWorld, player: u8, knowledge: u8) {
    let game = w.game.as_mut().unwrap();
    game.players
        .iter_mut()
        .find(|p| p.id == player)
        .unwrap()
        .first_hero_mut()
        .unwrap()
        .knowledge = knowledge;
}

// --- M13-T3 fog of war ---

/// One `'0'/'1'` mark per tile, x-major like `terrain`.
fn seen_string(v: &rustlands_core::game::MatchView) -> String {
    v.seen.clone().expect("the view carries its seen bitmap")
}

#[then(regex = r"the view marks \((\d+),(\d+)\) (un)?seen")]
async fn view_marks(w: &mut GameWorld, x: u8, y: u8, unseen: String) {
    let v = w.last_view.as_ref().expect("a built view");
    let seen = seen_string(v);
    let mark = seen
        .chars()
        .nth(x as usize * v.map_w as usize + y as usize)
        .expect("a mark at the tile");
    assert_eq!(
        mark,
        if unseen.is_empty() { '1' } else { '0' },
        "tile ({x},{y}) seen state"
    );
}

#[then(regex = r"the view sends no neutral stack on \((\d+),(\d+)\)")]
async fn view_withholds_neutral_at(w: &mut GameWorld, x: u8, y: u8) {
    let v = w.last_view.as_ref().expect("a built view");
    assert!(
        !v.neutrals.iter().any(|n| n.pos.x == x && n.pos.y == y),
        "the stack at ({x},{y}) rides the payload: {:?}",
        v.neutrals
    );
}

#[then("the view sends no neutral stack")]
async fn view_withholds_neutrals(w: &mut GameWorld) {
    let v = w.last_view.as_ref().expect("a built view");
    assert!(
        v.neutrals.is_empty(),
        "neutrals leaked into the view: {:?}",
        v.neutrals
    );
}

#[then(regex = r"the view sends a neutral stack on \((\d+),(\d+)\)")]
async fn view_lists_neutral(w: &mut GameWorld, x: u8, y: u8) {
    let v = w.last_view.as_ref().expect("a built view");
    assert!(
        v.neutrals.iter().any(|n| n.pos.x == x && n.pos.y == y),
        "neutral at ({x},{y}) missing from the view: {:?}",
        v.neutrals
    );
}

#[then(regex = r"the view sends the (scrap|cells|components) pile of (\d+) on \((\d+),(\d+)\)")]
async fn view_lists_pile(w: &mut GameWorld, resource: String, amount: u16, x: u8, y: u8) {
    let v = w.last_view.as_ref().expect("a built view");
    let want = match resource.as_str() {
        "scrap" => Resource::Scrap,
        "cells" => Resource::Cells,
        _ => Resource::Components,
    };
    assert!(
        v.piles
            .iter()
            .any(|p| p.pos.x == x && p.pos.y == y && p.resource == want && p.amount == amount),
        "{resource} pile at ({x},{y}) missing from the view: {:?}",
        v.piles
    );
}

#[then(regex = r"player (\d+)'s hero is absent from the view")]
async fn enemy_hero_absent(w: &mut GameWorld, player: u8) {
    let v = w.last_view.as_ref().expect("a built view");
    let hero = v
        .players
        .iter()
        .find(|p| p.id == player)
        .unwrap()
        .hero
        .as_ref();
    assert!(hero.is_none(), "the enemy hero leaked: {hero:?}");
}

#[then(regex = r"player (\d+)'s hero stands at \((\d+),(\d+)\) in the view")]
async fn enemy_hero_present(w: &mut GameWorld, player: u8, x: u8, y: u8) {
    let v = w.last_view.as_ref().expect("a built view");
    let hero = v
        .players
        .iter()
        .find(|p| p.id == player)
        .unwrap()
        .hero
        .as_ref()
        .expect("the enemy hero in sight");
    assert_eq!((hero.pos.x, hero.pos.y), (x, y));
}

#[tokio::main]
async fn main() {
    GameWorld::cucumber()
        .fail_on_skipped()
        .run_and_exit(concat!(env!("CARGO_MANIFEST_DIR"), "/features"))
        .await;
}
