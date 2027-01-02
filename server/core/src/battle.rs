//! The tactical battle board (M2): pure, deterministic, no wall time — like `game`.

use std::collections::{hash_map, HashMap, VecDeque};

use crate::game::{spell_by_name, spell_spec, SpellEffect, SpellKind, TargetClass, Unit};

pub const BATTLE_COLS: u8 = 15;
pub const BATTLE_ROWS: u8 = 11;

/// Pointy-top hex, odd-r offset coordinates (odd rows shifted right).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Hex {
    pub col: u8,
    pub row: u8,
}

/// Serializable battle snapshot, personalized per receiving side (`your_side`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BattleView {
    pub round: u32,
    pub winner: Option<u8>,
    pub acting: Option<String>,
    pub acting_side: Option<u8>,
    pub your_side: u8,
    pub stacks: Vec<BattleStackView>,
    /// M22-T2: the town's walls and towers, when this is a siege.
    #[serde(default)]
    pub siege: Option<SiegeView>,
    /// The round's acting order (living stacks only), for the client's queue
    /// strip; `#[serde(default)]` keeps older payloads deserializable.
    #[serde(default)]
    pub queue: Vec<BattleQueueView>,
    /// M12: your spell points, their cap, and the damage spell's price.
    #[serde(default)]
    pub your_mana: u16,
    #[serde(default)]
    pub your_mana_max: u16,
    /// M12: whether your hero still has this round's cast.
    #[serde(default)]
    pub can_cast: bool,
    /// M19-T1: your hero's book, with each spell's price, school and aim — the
    /// client builds its spell bar from this instead of fixed buttons.
    #[serde(default)]
    pub your_spells: Vec<BattleSpellView>,
    /// M32-T1: whether the side reading this view has a hero that can leave the
    /// field. Set by the transport: a town garrison and a neutral have nobody
    /// to save, so their side never offers the door.
    #[serde(default)]
    pub retreatable: bool,
}

/// M19-T1: one spell of the casting side's book as the board serves it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BattleSpellView {
    pub kind: SpellKind,
    pub name: String,
    pub school: crate::game::School,
    pub level: u8,
    pub cost: u16,
    pub target: crate::game::TargetClass,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BattleQueueView {
    pub kind: String,
    pub side: u8,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BattleStackView {
    pub kind: String,
    pub count: u16,
    pub side: u8,
    pub pos: Hex,
    pub speed: u16,
    pub ranged: bool,
    pub defending: bool,
    /// M12: attack bonus from `overcharge` (0 when unbuffed).
    #[serde(default)]
    pub atk_bonus: i32,
    /// M19-T2: signed defense mark from `stone_skin` / `meltdown`.
    #[serde(default)]
    pub def_bonus: i32,
    /// Current hit points of the WHOLE stack (count × unit hp, minus wounds).
    #[serde(default)]
    pub hp: u64,
    /// Hit points at deployment: the stack's health bar scale.
    #[serde(default)]
    pub hp_max: u64,
    /// M22-T1: the stack's spirits and fortune (-3..=3), for the HUD badges.
    #[serde(default)]
    pub morale: i8,
    #[serde(default)]
    pub luck: i8,
    /// M22-T3: what the creature does, in one word, for the HUD badge.
    #[serde(default)]
    pub ability: Option<String>,
}

/// The even-row and odd-row neighbor orders of odd-r pointy-top hexes.
fn hex_neighbors_unchecked(h: Hex) -> [(i32, i32); 6] {
    if h.row.is_multiple_of(2) {
        [(-1, 0), (1, 0), (-1, -1), (0, -1), (-1, 1), (0, 1)]
    } else {
        [(-1, 0), (1, 0), (0, -1), (1, -1), (0, 1), (1, 1)]
    }
}

pub fn hex_neighbors(h: Hex) -> Vec<Hex> {
    hex_neighbors_unchecked(h)
        .into_iter()
        .map(|(dc, dr)| Hex {
            col: (h.col as i32 + dc) as u8,
            row: (h.row as i32 + dr) as u8,
        })
        .filter(|n| n.col < BATTLE_COLS && n.row < BATTLE_ROWS)
        .collect()
}

pub fn hex_distance(a: Hex, b: Hex) -> u16 {
    let (x1, z1) = (
        a.col as i32 - (a.row as i32 - (a.row & 1) as i32) / 2,
        a.row as i32,
    );
    let (x2, z2) = (
        b.col as i32 - (b.row as i32 - (b.row & 1) as i32) / 2,
        b.row as i32,
    );
    let (y1, y2) = (-x1 - z1, -x2 - z2);
    ((x1 - x2).abs().max((y1 - y2).abs()).max((z1 - z2).abs())) as u16
}

/// BFS over passable hexes (blocked ones are impassable, including destinations —
/// two stacks never share a hex; approach via neighbors instead).
pub fn hex_path(from: Hex, to: Hex, blocked: &[Hex]) -> Option<Vec<Hex>> {
    if from == to {
        return Some(vec![]);
    }
    if blocked.contains(&to) {
        return None;
    }
    let mut prev: HashMap<Hex, Option<Hex>> = HashMap::new();
    let mut queue = VecDeque::new();
    prev.insert(from, None);
    queue.push_back(from);
    while let Some(p) = queue.pop_front() {
        if p == to {
            break;
        }
        for n in hex_neighbors(p) {
            if blocked.contains(&n) {
                continue;
            }
            // Only the FIRST discovery parents a node; overwriting prev later can
            // create same-layer cycles in the parent chain (infinite recovery walk).
            if let hash_map::Entry::Vacant(e) = prev.entry(n) {
                e.insert(Some(p));
                queue.push_back(n);
            }
        }
    }
    if !prev.contains_key(&to) {
        return None;
    }
    let mut path = vec![];
    let mut cur = Some(to);
    while let Some(c) = cur {
        if c == from {
            break;
        }
        path.push(c);
        cur = prev[&c];
    }
    path.reverse();
    Some(path)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BattleReject {
    NoStack,
    NoStackAt,
    NotAdjacent,
    NotEnemy,
    NotRanged,
    MustMelee,
    TooFar,
    NoPath,
    /// A side index outside 0/1 (a player id is not a battle side, #38).
    InvalidSide,
    /// M12: no such spell.
    UnknownSpell,
    /// M12: the hero already cast this round.
    AlreadyCast,
    /// M12: not enough spell points.
    NotEnoughMana,
    /// M12: the support spell needs a FRIENDLY stack.
    NotFriendly,
}

/// M22-T2: a wall segment on the siege map — an obstacle with hit points. It
/// blocks every path until it falls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wall {
    pub pos: Hex,
    pub hp: u16,
    pub hp_max: u16,
}

/// M22-T2: what a town's fortifications put on the battle map.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SiegeView {
    pub level: u8,
    pub walls: Vec<(Hex, u16, u16)>,
    pub towers: u8,
}

#[derive(Debug)]
pub struct BattleStack {
    pub unit: Unit,
    pub count: u16,        // alive units (derived from the pool)
    pub pool: u64,         // current total hit points
    pub initial_pool: u64, // hit points at deployment: the health bar's scale
    pub side: u8,          // 0 attacker, 1 defender
    pub pos: Hex,
    pub retaliations: u16, // per-round counter: 0 or 1
    pub defending: bool,   // +3 defense until its next turn
    /// M12: attack bonus from `overcharge`, until this stack's next action.
    pub atk_bonus: i32,
    /// M19-T1: defense mark from `stone_skin` / `meltdown` (signed), until the
    /// stack's next action.
    pub def_bonus: i32,
    /// M22-T1: spirits (-3..=3). A good stack may act twice, a shaken one may
    /// freeze — the only randomness HoMM3's battle has.
    pub morale: i8,
    /// M22-T1: fortune (-3..=3). A lucky blow lands 50 % harder, an unlucky one
    /// half as hard.
    pub luck: i8,
    /// M22-T3: what this creature does (M21's upgraded kinds only).
    pub ability: Option<crate::game::Ability>,
    /// M22-T3: a stalker slips the first melee blow of each round, once.
    pub evaded: bool,
}

/// M22-T1: the spirits a composition carries — a column of one kind marches
/// proud, a rag-tag of three kinds shuffles. Artefacts and skills add on top
/// through `Battle::set_morale_bonus`.
fn army_morale(army: &[(u16, crate::game::Unit)]) -> i8 {
    let mut kinds: Vec<&str> = army.iter().map(|(_, u)| u.kind).collect();
    kinds.sort_unstable();
    kinds.dedup();
    match kinds.len() {
        0 | 1 => 1,
        2 => 0,
        _ => -1,
    }
}

/// M22-T1: the dice's seed — an FNV-1a over the two armies, so the same fight
/// always rolls the same way and no caller has to remember to pass a seed.
fn seed_of(attacker: &[(u16, crate::game::Unit)], defender: &[(u16, crate::game::Unit)]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |bytes: &[u8]| {
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100_0000_01b3);
        }
    };
    for (side, army) in [(0u8, attacker), (1u8, defender)] {
        eat(&[side]);
        for (count, unit) in army.iter() {
            eat(unit.kind.as_bytes());
            eat(&count.to_le_bytes());
        }
    }
    h
}

#[derive(Debug)]
pub struct Battle {
    pub stacks: Vec<BattleStack>,
    pub queue: Vec<usize>,
    pub round: u32,
    pub winner: Option<u8>, // side
    /// (attack, defense) bonus per side from a participating hero's stats.
    pub hero_stats: [(i32, i32); 2],
    /// M17-T1: the hero's POWER per side - what scales a spell's damage.
    pub hero_power: [i32; 2],
    /// M12: spell points per side, and their cap (from the hero's level),
    /// mirrored from the hero by the transport.
    pub mana: [u16; 2],
    pub mana_max: [u16; 2],
    /// M19-T1: each side's book — the spells it may cast, mirrored from the hero.
    pub spells: [Vec<SpellKind>; 2],
    /// M12: one hero cast per side per round.
    pub casts: [bool; 2],
    /// M22-T1: the dice. Seeded from the two armies, so `autoplay`, the
    /// step-by-step path and a replay of the same fight all roll the same way.
    pub rng: u64,
    /// M22-T1: the stack that just acted twice (once, for the log), and the one
    /// that froze on its turn.
    pub last_extra: Option<usize>,
    pub last_frozen: Option<usize>,
    /// M22-T2: the town's walls, when this is a siege. Empty in a field battle.
    pub walls: Vec<Wall>,
    /// M30-T1: each side's carried machines — they fire every round and are not
    /// stacks: nothing can target or block them.
    pub machines: [Vec<crate::game::MachineKind>; 2],
    /// M22-T2: how many towers fire each round, and how hard.
    pub towers: u8,
    pub siege_level: u8,
}

impl Battle {
    /// Deploys stacks in their side's first/last column, vertically centered, and
    /// builds the round-1 initiative queue (speed desc, attackers first on ties).
    /// Issue #10 caps armies at 7 deployed slots.
    pub fn new(attacker: Vec<(u16, Unit)>, defender: Vec<(u16, Unit)>) -> Self {
        let mut stacks = vec![];
        for (side, army) in [(0u8, &attacker), (1u8, &defender)] {
            // Issue #10: up to 7 slots, deployed speed desc within the edge column.
            let mut deployed: Vec<&(u16, Unit)> = army.iter().collect();
            deployed.sort_by_key(|(_, unit)| std::cmp::Reverse(unit.speed));
            deployed.truncate(7);
            let n = deployed.len() as i32;
            let col = if side == 0 { 0 } else { BATTLE_COLS - 1 };
            for (i, (count, unit)) in deployed.into_iter().enumerate() {
                let dy = i as i32 - (n - 1) / 2;
                let row = 5 + dy;
                stacks.push(BattleStack {
                    unit: *unit,
                    count: *count,
                    pool: *count as u64 * unit.hp as u64,
                    initial_pool: *count as u64 * unit.hp as u64,
                    side,
                    pos: Hex {
                        col,
                        row: row.clamp(0, BATTLE_ROWS as i32 - 1) as u8,
                    },
                    retaliations: 0,
                    defending: false,
                    atk_bonus: 0,
                    def_bonus: 0,
                    morale: army_morale(army),
                    luck: 0,
                    ability: crate::game::unit_ability(unit.kind),
                    evaded: false,
                });
            }
        }
        let mut order: Vec<usize> = (0..stacks.len())
            .filter(|&i| stacks[i].count > 0) // dead stacks never occupy a queue slot
            .collect();
        // M22-T3: first strike wins the tie inside a speed band.
        order.sort_by_key(|&i| {
            (
                std::cmp::Reverse(stacks[i].unit.speed),
                stacks[i].ability != Some(crate::game::Ability::FirstStrike),
            )
        });
        // Stable sort keeps attacker stacks (lower index) ahead on equal speed.
        Self {
            stacks,
            queue: order,
            round: 1,
            winner: None,
            hero_stats: [(0, 0), (0, 0)],
            hero_power: [0, 0],
            mana: [0, 0],
            mana_max: [0, 0],
            spells: [vec![], vec![]],
            casts: [false, false],
            rng: seed_of(&attacker, &defender),
            last_extra: None,
            last_frozen: None,
            walls: vec![],
            machines: [vec![], vec![]],
            towers: 0,
            siege_level: 0,
        }
    }

    /// M30-T1: what a side carries into this battle.
    pub fn set_machines(&mut self, side: u8, kinds: Vec<crate::game::MachineKind>) {
        if side <= 1 {
            self.machines[side as usize] = kinds;
        }
    }

    /// M30-T1/T2: the machines fire once per round, before the stacks act. The
    /// ballista hits the enemy's biggest stack; the catapult only answers a wall.
    pub fn machines_fire(&mut self, hero_attack: [i32; 2]) {
        // The catapult first: a breach changes what the ballista can hit.
        if self.machines[0].contains(&crate::game::MachineKind::Catapult) && self.siege_level > 0 {
            let dmg = 50 * u16::from(self.siege_level);
            if let Some(seg) = self.walls.iter_mut().find(|w| w.hp > 0) {
                seg.hp = seg.hp.saturating_sub(dmg);
            }
        }
        if self.machines[0].contains(&crate::game::MachineKind::Ballista) {
            let power = 40 + 10 * u64::from(hero_attack[0].max(0) as u32);
            if let Some(i) = (0..self.stacks.len())
                .filter(|&i| self.stacks[i].side == 1 && self.stacks[i].count > 0)
                .max_by_key(|&i| (self.stacks[i].pool, std::cmp::Reverse(i)))
            {
                let s = &mut self.stacks[i];
                s.pool -= s.pool.min(power);
                s.count = s.pool.div_ceil(s.unit.hp as u64) as u16;
            }
        }
        if self.machines[1].contains(&crate::game::MachineKind::Ballista) {
            let power = 40 + 10 * u64::from(hero_attack[1].max(0) as u32);
            if let Some(i) = (0..self.stacks.len())
                .filter(|&i| self.stacks[i].side == 0 && self.stacks[i].count > 0)
                .max_by_key(|&i| (self.stacks[i].pool, std::cmp::Reverse(i)))
            {
                let s = &mut self.stacks[i];
                s.pool -= s.pool.min(power);
                s.count = s.pool.div_ceil(s.unit.hp as u64) as u16;
            }
        }
    }

    /// M22-T2: a town's fortifications — a three-segment wall across the board
    /// and one tower per level. Level 0 leaves the field battle untouched.
    pub fn set_siege(&mut self, level: u8) {
        self.siege_level = level.min(3);
        self.walls.clear();
        self.towers = self.siege_level;
        if self.siege_level == 0 {
            return;
        }
        let hp = 60 * u16::from(self.siege_level);
        let col = BATTLE_COLS - 4; // one column in from the defenders
        for row in [4, 5, 6] {
            self.walls.push(Wall {
                pos: Hex { col, row },
                hp,
                hp_max: hp,
            });
        }
    }

    /// M22-T2: the wall standing on a hex, if any.
    fn wall_at(&self, pos: Hex) -> Option<usize> {
        self.walls.iter().position(|w| w.pos == pos && w.hp > 0)
    }

    /// M22-T2: every standing segment, for the movement paths.
    fn wall_hexes(&self) -> Vec<Hex> {
        self.walls
            .iter()
            .filter(|w| w.hp > 0)
            .map(|w| w.pos)
            .collect()
    }

    /// M22-T2: a blow aimed at the wall — the shooter spends its action and the
    /// segment takes the damage. Returns true when the target was a wall.
    fn hit_wall(&mut self, idx: usize, target: Hex) -> bool {
        let Some(w) = self.wall_at(target) else {
            return false;
        };
        let dmg = self.stacks[idx].count as u64 * u64::from(self.stacks[idx].unit.damage);
        let seg = &mut self.walls[w];
        seg.hp = seg.hp.saturating_sub(dmg.min(u64::from(u16::MAX)) as u16);
        true
    }

    /// M22-T2: the towers fire at the attacker's strongest standing stack, once
    /// per round, while the wall still stands.
    pub fn towers_fire(&mut self) {
        if self.towers == 0 || self.walls.iter().all(|w| w.hp == 0) {
            return;
        }
        let power = 4 * u64::from(self.siege_level);
        if let Some(i) = (0..self.stacks.len())
            .filter(|&i| self.stacks[i].side == 0 && self.stacks[i].count > 0)
            .max_by_key(|&i| (self.stacks[i].pool, std::cmp::Reverse(i)))
        {
            let s = &mut self.stacks[i];
            s.pool -= s.pool.min(power);
            s.count = s.pool.div_ceil(s.unit.hp as u64) as u16;
        }
    }

    /// M22-T1: the spirits a side's artefacts and skills add, on top of what the
    /// army's composition already says. Clamped like HoMM3's own scale.
    pub fn set_morale_bonus(&mut self, side: u8, bonus: i8) -> Result<(), BattleReject> {
        if side > 1 {
            return Err(BattleReject::InvalidSide);
        }
        for s in self.stacks.iter_mut().filter(|s| s.side == side) {
            s.morale = (s.morale + bonus).clamp(-3, 3);
        }
        Ok(())
    }

    /// M22-T1: a side's fortune, likewise from its hero's gear.
    pub fn set_luck(&mut self, side: u8, luck: i8) -> Result<(), BattleReject> {
        if side > 1 {
            return Err(BattleReject::InvalidSide);
        }
        for s in self.stacks.iter_mut().filter(|s| s.side == side) {
            s.luck = luck.clamp(-3, 3);
        }
        Ok(())
    }

    /// M22-T1: one die, a pure function of the state so every path agrees.
    fn roll(&mut self, salt: u64) -> u64 {
        self.rng = self
            .rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407)
            ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.rng >> 33
    }

    /// M22-T1: fortune turns a blow — 1 in 24 per point of luck either way.
    fn lucky_hit(&mut self, actor_idx: usize, hit: u64) -> u64 {
        let luck = self.stacks[actor_idx].luck;
        if luck == 0 {
            return hit;
        }
        let d = self.roll(actor_idx as u64 + 1) % 24;
        if luck > 0 && d < luck as u64 {
            return hit * 3 / 2;
        }
        if luck < 0 && d < (-luck) as u64 {
            return (hit / 2).max(1);
        }
        hit
    }

    /// Applies a side's hero primary stats (M17-T1): attack and defense ride the
    /// same channel the damage paths already read, power is kept for spells.
    /// Sides are battle positions 0/1, never player ids.
    pub fn set_hero_stats(
        &mut self,
        side: u8,
        attack: i32,
        defense: i32,
        power: i32,
    ) -> Result<(), BattleReject> {
        if side > 1 {
            return Err(BattleReject::InvalidSide);
        }
        self.hero_stats[side as usize] = (attack, defense);
        self.hero_power[side as usize] = power;
        Ok(())
    }

    /// M15-T2: the fortification chain stiffens the defending side. It rides the
    /// hero-stat channel, which every damage path already reads.
    pub fn set_defense_bonus(&mut self, side: u8, bonus: i32) -> Result<(), BattleReject> {
        if side > 1 {
            return Err(BattleReject::InvalidSide);
        }
        self.hero_stats[side as usize].1 += bonus;
        Ok(())
    }

    /// M12: seeds a side's spell points and their cap (the transport mirrors the
    /// hero's pool). Sides are battle positions 0/1, never player ids.
    pub fn set_mana(&mut self, side: u8, mana: u16, mana_max: u16) -> Result<(), BattleReject> {
        if side > 1 {
            return Err(BattleReject::InvalidSide);
        }
        self.mana[side as usize] = mana.min(mana_max);
        self.mana_max[side as usize] = mana_max;
        Ok(())
    }

    /// M12: the support spell's attack bonus (its price rides the book now).
    pub const BUFF_ATTACK: i32 = 3;

    /// M19-T1: the book this side may cast from (the transport mirrors the
    /// hero's `spells`). Sides are battle positions 0/1, never player ids.
    pub fn set_spells(&mut self, side: u8, spells: &[SpellKind]) -> Result<(), BattleReject> {
        if side > 1 {
            return Err(BattleReject::InvalidSide);
        }
        self.spells[side as usize] = spells.to_vec();
        Ok(())
    }

    /// M19-T1: `base + per_power x (power - 1)`, the shape `static_burst` pinned,
    /// with the `max(1)` guard so a stat-less side still casts the base amount.
    fn amount(base: u16, per_power: u16, power: i32) -> u64 {
        u64::from(base) + u64::from(per_power) * u64::from(power.max(1).saturating_sub(1) as u8)
    }

    /// M19-T1: takes `hp` hit points off one stack, recomputing its count from
    /// the pool the way every damage path does.
    fn wound(&mut self, idx: usize, hp: u64) {
        let s = &mut self.stacks[idx];
        s.pool -= s.pool.min(hp);
        s.count = s.pool.div_ceil(s.unit.hp as u64) as u16;
    }

    /// M19-T1: gives `hp` hit points back, capped at the stack's deployment pool
    /// (a spell never raises a stack above what it deployed with).
    fn mend(&mut self, idx: usize, hp: u64) {
        let s = &mut self.stacks[idx];
        s.pool = (s.pool + hp).min(s.initial_pool);
        s.count = s.pool.div_ceil(s.unit.hp as u64) as u16;
    }

    /// The hero casts a spell from its book — one cast per round per side, never
    /// touching the queue: the acting stack keeps its turn.
    pub fn cast_spell(&mut self, side: u8, spell: &str, target: Hex) -> Result<(), BattleReject> {
        if side > 1 {
            return Err(BattleReject::InvalidSide);
        }
        let s = side as usize;
        let Some(kind) = spell_by_name(spell) else {
            return Err(BattleReject::UnknownSpell);
        };
        let spec = spell_spec(kind);
        if !self.spells[s].contains(&kind) {
            return Err(BattleReject::UnknownSpell);
        }
        if self.casts[s] {
            return Err(BattleReject::AlreadyCast);
        }
        if self.mana[s] < spec.cost {
            return Err(BattleReject::NotEnoughMana);
        }
        let power = self.hero_power[s];
        match spec.effect {
            SpellEffect::DamageAll { base, per_power } => {
                let hp = Self::amount(base, per_power, power);
                for i in 0..self.stacks.len() {
                    if self.stacks[i].count > 0 && self.stacks[i].side != side {
                        self.wound(i, hp);
                    }
                }
            }
            SpellEffect::HealAll { base, per_power } => {
                let hp = Self::amount(base, per_power, power);
                for i in 0..self.stacks.len() {
                    if self.stacks[i].side == side {
                        self.mend(i, hp);
                    }
                }
            }
            SpellEffect::Dispel => {
                let idx = self.aim(side, spec.target, target)?;
                self.stacks[idx].atk_bonus = 0;
                self.stacks[idx].def_bonus = 0;
                self.stacks[idx].defending = false;
            }
            SpellEffect::Attack(delta) => {
                let idx = self.aim(side, spec.target, target)?;
                self.stacks[idx].atk_bonus += delta;
            }
            SpellEffect::Defense(delta) => {
                let idx = self.aim(side, spec.target, target)?;
                self.stacks[idx].def_bonus += delta;
            }
            SpellEffect::Damage { base, per_power } => {
                let idx = self.aim(side, spec.target, target)?;
                let hp = Self::amount(base, per_power, power);
                self.wound(idx, hp);
            }
            SpellEffect::Heal { base, per_power } => {
                let idx = self.aim(side, spec.target, target)?;
                let hp = Self::amount(base, per_power, power);
                self.mend(idx, hp);
            }
            SpellEffect::Raise { base, per_power } => {
                // Unlike `Heal`, a raised stack may be one that was wiped: it
                // rejoins the round order at the next rebuild (it does not take
                // a turn it never had).
                let idx = self.raise_target(side, target)?;
                let hp = Self::amount(base, per_power, power);
                self.mend(idx, hp);
            }
            // M19-T4: a map spell is not a battle spell, even if the book
            // carries it — there is no board to cast it on.
            SpellEffect::Adventure { .. } => return Err(BattleReject::UnknownSpell),
        }
        self.mana[s] -= spec.cost;
        self.casts[s] = true;
        self.check_winner();
        Ok(())
    }

    /// The stack a single-target spell is aimed at, validated against the
    /// spell's target class (empty hex -> NoStackAt, wrong side -> NotEnemy /
    /// NotFriendly, the way the M12 spells already answered).
    fn aim(&self, side: u8, class: TargetClass, target: Hex) -> Result<usize, BattleReject> {
        let idx = self
            .stacks
            .iter()
            .position(|st| st.pos == target && st.count > 0)
            .ok_or(BattleReject::NoStackAt)?;
        let friendly = self.stacks[idx].side == side;
        match class {
            TargetClass::Any => {}
            TargetClass::Enemy | TargetClass::AllEnemies if friendly => {
                return Err(BattleReject::NotEnemy)
            }
            TargetClass::Friend | TargetClass::AllFriends if !friendly => {
                return Err(BattleReject::NotFriendly)
            }
            _ => {}
        }
        Ok(idx)
    }

    /// A raise may aim at a stack that was wiped (count 0) — the only effect that
    /// brings one back.
    fn raise_target(&self, side: u8, target: Hex) -> Result<usize, BattleReject> {
        let idx = self
            .stacks
            .iter()
            .position(|st| st.pos == target && st.side == side)
            .ok_or(BattleReject::NoStackAt)?;
        Ok(idx)
    }

    /// Serializable snapshot for a receiving side.
    pub fn view(&self, your_side: u8) -> BattleView {
        let acting = self.queue.first().filter(|&&i| self.stacks[i].count > 0);
        BattleView {
            round: self.round,
            winner: self.winner,
            acting: acting.map(|&i| self.stacks[i].unit.kind.to_string()),
            acting_side: acting.map(|&i| self.stacks[i].side),
            your_side,
            siege: if self.siege_level == 0 {
                None
            } else {
                Some(SiegeView {
                    level: self.siege_level,
                    walls: self.walls.iter().map(|w| (w.pos, w.hp, w.hp_max)).collect(),
                    towers: self.towers,
                })
            },
            stacks: self
                .stacks
                .iter()
                .filter(|s| s.count > 0)
                .map(|s| BattleStackView {
                    kind: s.unit.kind.to_string(),
                    count: s.count,
                    side: s.side,
                    pos: s.pos,
                    speed: s.unit.speed,
                    ranged: s.unit.ranged,
                    defending: s.defending,
                    atk_bonus: s.atk_bonus,
                    def_bonus: s.def_bonus,
                    hp: s.pool,
                    hp_max: s.initial_pool,
                    morale: s.morale,
                    luck: s.luck,
                    ability: s.ability.map(|a| crate::game::ability_name(a).to_string()),
                })
                .collect(),
            queue: self
                .queue
                .iter()
                .filter(|&&i| self.stacks[i].count > 0)
                .map(|&i| BattleQueueView {
                    kind: self.stacks[i].unit.kind.to_string(),
                    side: self.stacks[i].side,
                })
                .collect(),
            your_mana: self.mana[your_side.min(1) as usize],
            your_mana_max: self.mana_max[your_side.min(1) as usize],
            can_cast: !self.casts[your_side.min(1) as usize],
            your_spells: self.spells[your_side.min(1) as usize]
                .iter()
                .map(|&kind| {
                    let spec = spell_spec(kind);
                    BattleSpellView {
                        kind,
                        name: spec.name.to_string(),
                        school: spec.school,
                        level: spec.level,
                        cost: spec.cost,
                        target: spec.target,
                    }
                })
                .collect(),
            // The transport decides who can walk away (M32-T1); the board only
            // knows stacks, not the heroes standing behind them.
            retreatable: false,
        }
    }

    /// Round-1 acting order (speed desc, attacker first on ties).
    pub fn round1_order(&self) -> Vec<&BattleStack> {
        self.queue.iter().map(|&i| &self.stacks[i]).collect()
    }

    /// Current full queue view (with any wait-induced reorder).
    pub fn current_order(&self) -> Vec<&BattleStack> {
        self.round1_order()
    }

    /// Test fixture / transport helper: teleport the first alive stack of `kind`.
    pub fn place(&mut self, kind: &str, pos: Hex) {
        if let Some(s) = self
            .stacks
            .iter_mut()
            .find(|s| s.unit.kind == kind && s.count > 0)
        {
            s.pos = pos;
        }
    }

    /// A ranged stack shoots any enemy stack on the board; no adjacency, no retaliation.
    /// With an enemy adjacent, a ranged stack must melee instead.
    pub fn shoot(&mut self, kind: &str, target: Hex) -> Result<(), BattleReject> {
        let idx = self
            .stacks
            .iter()
            .position(|s| s.unit.kind == kind && s.count > 0)
            .ok_or(BattleReject::NoStack)?;
        let (a_pos, a_side, unit) = {
            let a = &self.stacks[idx];
            (a.pos, a.side, a.unit)
        };
        if !unit.ranged {
            return Err(BattleReject::NotRanged);
        }
        let adjacent = hex_neighbors(a_pos);
        let has_adjacent_enemy = self
            .stacks
            .iter()
            .any(|s| s.count > 0 && s.side != a_side && adjacent.contains(&s.pos));
        if has_adjacent_enemy {
            return Err(BattleReject::MustMelee);
        }
        self.shoot_at(idx, target)
    }

    /// Melee strike: the first alive stack of `actor_kind` strikes `target`.
    pub fn strike(&mut self, actor_kind: &str, target: Hex) -> Result<(), BattleReject> {
        let idx = self
            .stacks
            .iter()
            .position(|s| s.unit.kind == actor_kind && s.count > 0)
            .ok_or(BattleReject::NoStack)?;
        self.strike_at(idx, target)
    }

    /// The acting stack passes: moved to the END of the current round queue (HoMM "espera").
    pub fn wait_front(&mut self) {
        let stack_idx = self.queue.remove(0);
        self.queue.push(stack_idx);
    }

    /// The `kind`-named acting stack passes (fixture/test convenience form).
    pub fn wait(&mut self, kind: &str) -> Result<(), BattleReject> {
        let idx = self
            .queue
            .iter()
            .position(|&i| {
                let s = &self.stacks[i];
                s.unit.kind == kind && s.count > 0
            })
            .ok_or(BattleReject::NoStack)?;
        let stack_idx = self.queue.remove(idx);
        self.queue.push(stack_idx);
        Ok(())
    }

    /// Defend: +3 defense until the stack's next real action (not just the round end).
    pub fn defend_at(&mut self, actor_idx: usize) -> Result<(), BattleReject> {
        self.stacks[actor_idx].defending = true;
        Ok(())
    }

    /// Defend by kind (fixture/test convenience form).
    pub fn defend(&mut self, kind: &str) -> Result<(), BattleReject> {
        let idx = self
            .stacks
            .iter()
            .position(|s| s.unit.kind == kind && s.count > 0)
            .ok_or(BattleReject::NoStack)?;
        self.defend_at(idx)
    }

    /// A stack walks up to its speed toward `dest` (occupants block the path).
    pub fn walk(&mut self, kind: &str, dest: Hex) -> Result<(), BattleReject> {
        let idx = self
            .stacks
            .iter()
            .position(|s| s.unit.kind == kind && s.count > 0)
            .ok_or(BattleReject::NoStack)?;
        self.walk_at(idx, dest)
    }

    /// Melee strike by acting-stack index (the battle loop uses this). The actor's
    /// defending bonus expires with its action — cleared only on success.
    pub fn strike_at(&mut self, actor_idx: usize, target: Hex) -> Result<(), BattleReject> {
        let (a_pos, a_stats) = {
            let a = &self.stacks[actor_idx];
            (a.pos, a.unit)
        };
        // M22-T2: a blow at the wall breaks it instead of a stack.
        if self.hit_wall(actor_idx, target) {
            self.clear_turn_marks(actor_idx);
            return Ok(());
        }
        let d_idx = self
            .stacks
            .iter()
            .position(|s| s.pos == target && s.count > 0)
            .ok_or(BattleReject::NoStackAt)?;
        if self.stacks[d_idx].side == self.stacks[actor_idx].side {
            // Friendly fire is not a thing — the target must be the other side.
            return Err(BattleReject::NotEnemy);
        }
        if hex_distance(a_pos, target) != 1 {
            return Err(BattleReject::NotAdjacent);
        }
        let defense_eff = self.defense_used(&self.stacks[d_idx]);
        let attack_eff = self.attack_used(&self.stacks[actor_idx]);
        let mut d_hit = self.lucky_hit(
            actor_idx,
            self.stacks[actor_idx].count as u64
                * u64::from(a_stats.damage)
                * Self::coeff(attack_eff - defense_eff)
                / 100,
        );
        // M22-T3: a stalker slips the first melee blow of the round.
        if self.stacks[d_idx].ability == Some(crate::game::Ability::Evade)
            && !self.stacks[d_idx].evaded
        {
            self.stacks[d_idx].evaded = true;
            d_hit = 0;
        }
        // M29-T3: a castellan's aegis halves the first blow it takes each round.
        if d_hit > 0
            && self.stacks[d_idx].ability == Some(crate::game::Ability::Aegis)
            && !self.stacks[d_idx].evaded
        {
            self.stacks[d_idx].evaded = true;
            d_hit = (d_hit / 2).max(1);
        }
        // M29-T3: a berserker below half its pool swings half again as hard.
        if d_hit > 0
            && self.stacks[actor_idx].ability == Some(crate::game::Ability::Frenzy)
            && self.stacks[actor_idx].pool * 2 < self.stacks[actor_idx].initial_pool
        {
            d_hit = d_hit * 3 / 2;
        }
        // M22-T3: dire wolves bite twice.
        if d_hit > 0 && self.stacks[actor_idx].ability == Some(crate::game::Ability::DoubleStrike) {
            d_hit *= 2;
        }
        {
            let defender = &mut self.stacks[d_idx];
            defender.pool -= defender.pool.min(d_hit);
            defender.count = defender.pool.div_ceil(defender.unit.hp as u64) as u16;
        }
        // M22-T3: a revenant drinks half of what it deals, up to its full stack.
        if d_hit > 0 && self.stacks[actor_idx].ability == Some(crate::game::Ability::Drain) {
            let a = &mut self.stacks[actor_idx];
            let cap = a.initial_pool;
            a.pool = (a.pool + d_hit / 2).min(cap);
            a.count = a.pool.div_ceil(a.unit.hp as u64) as u16;
        }
        // One retaliation per round from the defender, while it still stands.
        if self.stacks[d_idx].pool > 0 && self.stacks[d_idx].retaliations == 0 {
            let defender = &mut self.stacks[d_idx];
            defender.retaliations += 1;
            let alive = defender.pool.div_ceil(defender.unit.hp as u64);
            let a_hit = alive
                * u64::from(defender.unit.damage)
                * Self::coeff(
                    self.attack_used(&self.stacks[d_idx])
                        - self.defense_used(&self.stacks[actor_idx]),
                )
                / 100;
            let actor = &mut self.stacks[actor_idx];
            actor.pool -= actor.pool.min(a_hit);
            actor.count = actor.pool.div_ceil(actor.unit.hp as u64) as u16;
        }
        self.clear_turn_marks(actor_idx);
        Ok(())
    }

    /// coeff formula: 100 + 5 x (attack - defense), clamped to 10%.
    fn coeff(diff: i32) -> u64 {
        (100 + 5 * diff).max(10) as u64
    }

    /// A stack's attack including its side's hero bonus and any overcharge.
    fn attack_used(&self, stack: &BattleStack) -> i32 {
        i32::from(stack.unit.attack) + self.hero_stats[stack.side as usize].0 + stack.atk_bonus
    }

    /// A stack's defense including its side's hero bonus, its spell mark and the
    /// defend mark.
    fn defense_used(&self, stack: &BattleStack) -> i32 {
        // M29-T3: a praetorian standing its ground is two harder to hit.
        let steadfast = if stack.ability == Some(crate::game::Ability::Steadfast) && stack.defending
        {
            2
        } else {
            0
        };
        i32::from(stack.unit.defense)
            + self.hero_stats[stack.side as usize].1
            + stack.def_bonus
            + steadfast
            + if stack.defending { 3 } else { 0 }
    }

    /// Ranged shot by acting-stack index (no adjacency requirement, no retaliation).
    /// Ranged shot by acting-stack index. The ranged-only and must-melee checks
    /// live here (per-actor), so any dispatcher gets the same guard rails. The
    /// defending bonus clears only on a successful shot.
    pub fn shoot_at(&mut self, actor_idx: usize, target: Hex) -> Result<(), BattleReject> {
        let (a_pos, a_side, a_stats) = {
            let a = &self.stacks[actor_idx];
            (a.pos, a.side, a.unit)
        };
        if !a_stats.ranged {
            return Err(BattleReject::NotRanged);
        }
        let adjacent = hex_neighbors(a_pos);
        let has_adjacent_enemy = self
            .stacks
            .iter()
            .any(|s| s.count > 0 && s.side != a_side && adjacent.contains(&s.pos));
        if has_adjacent_enemy {
            return Err(BattleReject::MustMelee);
        }
        // M22-T2: archers break the wall too.
        if self.hit_wall(actor_idx, target) {
            self.clear_turn_marks(actor_idx);
            return Ok(());
        }
        let d_idx = self
            .stacks
            .iter()
            .position(|s| s.pos == target && s.count > 0)
            .ok_or(BattleReject::NoStackAt)?;
        if self.stacks[d_idx].side == self.stacks[actor_idx].side {
            // Friendly fire is not a thing — the target must be the other side.
            return Err(BattleReject::NotEnemy);
        }
        // M22-T3: a marksman's shot goes through the shields.
        let defense_eff = if self.stacks[actor_idx].ability == Some(crate::game::Ability::Pierce) {
            0
        } else {
            self.defense_used(&self.stacks[d_idx])
        };
        let d_hit = self.lucky_hit(
            actor_idx,
            self.stacks[actor_idx].count as u64
                * u64::from(a_stats.damage)
                * Self::coeff(self.attack_used(&self.stacks[actor_idx]) - defense_eff)
                / 100,
        );
        let defender = &mut self.stacks[d_idx];
        defender.pool -= defender.pool.min(d_hit);
        defender.count = defender.pool.div_ceil(defender.unit.hp as u64) as u16;
        self.clear_turn_marks(actor_idx);
        Ok(())
    }

    /// A stack walks up to its speed toward `dest`; the actor's defending bonus
    /// expires with the move.
    pub fn walk_at(&mut self, actor_idx: usize, dest: Hex) -> Result<(), BattleReject> {
        self.clear_turn_marks(actor_idx);
        let (from, speed) = {
            let s = &self.stacks[actor_idx];
            (s.pos, s.unit.speed)
        };
        let mut blocked: Vec<Hex> = self
            .stacks
            .iter()
            .enumerate()
            .filter(|(i, s)| *i != actor_idx && s.count > 0)
            .map(|(_, s)| s.pos)
            .collect();
        // M22-T2: a standing wall is an obstacle like a stack (the defender's own
        // side walks out of the gate — the walls are the ATTACKER's problem).
        if self.stacks[actor_idx].side == 0 {
            blocked.extend(self.wall_hexes());
        }
        let path = hex_path(from, dest, &blocked).ok_or(BattleReject::NoPath)?;
        if path.len() as u16 > speed {
            return Err(BattleReject::TooFar);
        }
        {
            let s = &mut self.stacks[actor_idx];
            for step in path {
                s.pos = step;
            }
        }
        self.clear_turn_marks(actor_idx);
        Ok(())
    }

    /// Clears the marks that expire when a stack takes its action.
    fn clear_turn_marks(&mut self, idx: usize) {
        self.stacks[idx].defending = false;
        self.stacks[idx].atk_bonus = 0;
        self.stacks[idx].def_bonus = 0;
    }

    /// Rebuilds the queue from the alive stacks (speed desc, attacker first on ties).
    fn rebuild_queue(&mut self) {
        self.queue = (0..self.stacks.len())
            .filter(|&i| self.stacks[i].count > 0)
            .collect();
        self.queue.sort_by_key(|&i| {
            (
                std::cmp::Reverse(self.stacks[i].unit.speed),
                self.stacks[i].ability != Some(crate::game::Ability::FirstStrike),
            )
        });
    }

    /// Passes to the next acting stack; rolls a new round when the queue empties.
    /// Defeated stacks never act: they are skipped on the way. `defending` is NOT
    /// cleared here — it expires when that stack next acts, even across rounds.
    pub fn advance(&mut self) {
        let acted = self.queue.remove(0);
        self.last_extra = None;
        self.last_frozen = None;
        // M22-T1: good spirits buy another action, once per turn.
        if self.stacks[acted].count > 0 {
            let morale = self.stacks[acted].morale;
            if morale > 0 && self.roll(acted as u64 + 7) % 24 < morale as u64 {
                self.queue.insert(0, acted);
                self.last_extra = Some(acted);
                return;
            }
        }
        self.settle_queue();
    }

    /// Skips the dead and the frozen until somebody can act; a new round when
    /// nobody is left. Extracted from `advance` so the freeze path reuses it.
    fn settle_queue(&mut self) {
        loop {
            if self.queue.is_empty() {
                self.round += 1;
                for s in &mut self.stacks {
                    s.retaliations = 0;
                    s.evaded = false; // M22-T3: a stalker slips one blow per round
                                      // M29-T3: brood queens regrow a tenth of their stack a round.
                    if s.ability == Some(crate::game::Ability::Spawn) && s.count > 0 {
                        let cap = s.initial_pool;
                        s.pool = (s.pool + cap / 10).min(cap);
                        s.count = s.pool.div_ceil(s.unit.hp as u64) as u16;
                    }
                }
                self.casts = [false, false]; // M12: a new round re-arms the heroes
                                             // M30: the machines answer once a round, before the stacks.
                let hero_attack = [self.hero_stats[0].0, self.hero_stats[1].0];
                self.machines_fire(hero_attack);
                self.towers_fire(); // M22-T2: the walls answer once a round
                self.rebuild_queue();
                if self.queue.is_empty() {
                    return;
                }
            }
            while !self.queue.is_empty() && self.stacks[self.queue[0]].count == 0 {
                self.queue.remove(0);
            }
            if self.queue.is_empty() {
                continue;
            }
            // M22-T1: bad spirits freeze a stack — it loses this turn.
            let front = self.queue[0];
            let morale = self.stacks[front].morale;
            if morale < 0 && self.roll(front as u64 + self.round as u64) % 12 < (-morale) as u64 {
                self.queue.remove(0);
                self.last_frozen = Some(front);
                continue;
            }
            return;
        }
    }

    fn alive_side(&self, side: u8) -> bool {
        self.stacks.iter().any(|s| s.side == side && s.count > 0)
    }

    /// Alive stacks of one side as army entries (hero armies store these).
    pub fn survivors(&self, side: u8) -> Vec<crate::game::HeroStack> {
        let mut out: Vec<crate::game::HeroStack> = vec![];
        for s in self.stacks.iter().filter(|s| s.side == side && s.count > 0) {
            if let Some(entry) = out.iter_mut().find(|e| e.unit.kind == s.unit.kind) {
                entry.count += s.count;
            } else {
                out.push(crate::game::HeroStack {
                    unit: s.unit,
                    count: s.count,
                });
            }
        }
        out
    }

    /// Detects a finished battle (a side wiped out) and records the winning side.
    pub fn check_winner(&mut self) {
        if self.winner.is_none() {
            let (a, d) = (self.alive_side(0), self.alive_side(1));
            if !a || !d {
                self.winner = Some(if a { 0 } else { 1 });
            }
        }
    }

    /// Greedy deterministic auto-play until one side is wiped out (quick resolve).
    pub fn autoplay(&mut self) {
        for _ in 0..1000 {
            self.check_winner();
            if self.winner.is_some() {
                return;
            }
            if self.queue.is_empty() {
                self.rebuild_queue();
            }
            self.greedy_turn();
            self.check_winner();
            self.advance();
        }
        // Stalemate guard: resolve by total remaining hit points.
        let pool = |side: u8| {
            self.stacks
                .iter()
                .filter(|s| s.side == side)
                .map(|s| s.pool)
                .sum::<u64>()
        };
        self.winner = Some(if pool(0) >= pool(1) { 0 } else { 1 });
    }

    /// Greedy auto-play while the front of the queue belongs to `side`
    /// (the server runs the neutral side between the players' actions).
    pub fn play_side_turns(&mut self, side: u8) {
        for _ in 0..1000 {
            self.check_winner();
            if self.winner.is_some() {
                return;
            }
            self.bot_cast(side);
            self.check_winner();
            if self.winner.is_some() {
                return;
            }
            if self.queue.is_empty() {
                self.rebuild_queue();
            }
            if self.stacks[self.queue[0]].count == 0 || self.stacks[self.queue[0]].side != side {
                return;
            }
            self.greedy_turn();
            self.check_winner();
            self.advance();
        }
    }

    /// M12: the server-controlled side's hero spends its round's cast on the
    /// biggest enemy stack (ties: the lowest index — deterministic), before its
    /// stacks act. A side with no mana (a neutral) simply does nothing.
    fn bot_cast(&mut self, side: u8) {
        if side > 1
            || self.casts[side as usize]
            || self.mana[side as usize] < spell_spec(SpellKind::StaticBurst).cost
        {
            return;
        }
        let target = (0..self.stacks.len())
            .filter(|&i| self.stacks[i].count > 0 && self.stacks[i].side != side)
            .max_by_key(|&i| (self.stacks[i].pool, std::cmp::Reverse(i)));
        if let Some(i) = target {
            let pos = self.stacks[i].pos;
            let _ = self.cast_spell(side, "static_burst", pos);
        }
    }

    /// One greedy action for the current acting stack.
    fn greedy_turn(&mut self) {
        let idx = self.queue[0];
        let enemies: Vec<usize> = (0..self.stacks.len())
            .filter(|&i| self.stacks[i].count > 0 && self.stacks[i].side != self.stacks[idx].side)
            .collect();
        if enemies.is_empty() {
            return;
        }
        let a_pos = self.stacks[idx].pos;
        let unit = self.stacks[idx].unit;
        let target = *enemies
            .iter()
            .min_by_key(|&&i| {
                (
                    hex_distance(a_pos, self.stacks[i].pos),
                    self.stacks[i].pool,
                    i,
                )
            })
            .unwrap();
        let t_pos = self.stacks[target].pos;
        let dist = hex_distance(a_pos, t_pos);
        if unit.ranged && dist > 1 {
            let _ = self.shoot_at(idx, t_pos);
            return;
        }
        if dist == 1 {
            self.clear_turn_marks(idx);
            let _ = self.strike_at(idx, t_pos);
            return;
        }
        if self.walk_toward(idx, t_pos)
            && self.winner.is_none()
            && hex_distance(self.stacks[idx].pos, t_pos) == 1
        {
            let _ = self.strike_at(idx, t_pos);
        }
    }

    /// Walks up to `speed` steps along the path toward `dest`; when `dest` itself
    /// is blocked (a foe's hex) the nearest reachable approach is used.
    fn walk_toward(&mut self, actor_idx: usize, dest: Hex) -> bool {
        if self.walk_steps(actor_idx, dest) {
            return true;
        }
        hex_neighbors(dest)
            .into_iter()
            .any(|n| self.walk_steps(actor_idx, n))
    }

    /// Walks up to `speed` steps along the path toward `dest` (partial approach).
    fn walk_steps(&mut self, actor_idx: usize, dest: Hex) -> bool {
        let (from, speed) = {
            let s = &self.stacks[actor_idx];
            (s.pos, s.unit.speed)
        };
        let blocked: Vec<Hex> = self
            .stacks
            .iter()
            .enumerate()
            .filter(|(i, s)| *i != actor_idx && s.count > 0)
            .map(|(_, s)| s.pos)
            .collect();
        let Some(path) = hex_path(from, dest, &blocked) else {
            return false;
        };
        let steps = (speed as usize).min(path.len());
        if steps == 0 {
            return false;
        }
        self.walk_at(actor_idx, path[steps - 1]).is_ok()
    }
}

/// "10 riflemen; 6 archers (speed 3)" → (count, unit) pairs.
pub fn parse_army(text: &str) -> Vec<(u16, Unit)> {
    text.split(';')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(|p| {
            let base = p.split('(').next().unwrap().trim();
            let (count, name) = base.split_once(' ').unwrap();
            (count.parse().unwrap(), unit_kind(name))
        })
        .collect()
}

pub fn unit_kind(name: &str) -> Unit {
    match name {
        "archers" => crate::game::ARCHER,
        "raiders" => crate::game::RAIDER,
        "wolves" => crate::game::WOLF,
        "scavengers" => crate::game::SCAVENGER,
        "ghouls" => crate::game::GHOUL,
        // M21-T1: the upgraded half — an unnamed kind silently seeds riflemen.
        "veterans" => crate::game::VETERAN,
        "marksmen" => crate::game::MARKSMAN,
        "marauders" => crate::game::MARAUDER,
        "stalkers" => crate::game::STALKER,
        "dire wolves" => crate::game::DIRE_WOLF,
        "revenants" => crate::game::REVENANT,
        // M29-T1: rungs four and five.
        "sentinels" => crate::game::SENTINEL,
        "wardens" => crate::game::WARDEN,
        "brutes" => crate::game::BRUTE,
        "hive lords" => crate::game::HIVE_LORD,
        "praetorians" => crate::game::PRAETORIAN,
        "castellans" => crate::game::CASTELLAN,
        "berserkers" => crate::game::BERSERKER,
        "brood queens" => crate::game::BROOD_QUEEN,
        _ => crate::game::RIFLEMAN,
    }
}

#[cfg(test)]
mod path_tests {
    use super::*;

    #[test]
    fn hex_path_weaves_around_a_blocked_midpoint() {
        let from = Hex { col: 0, row: 5 };
        let to = Hex { col: 3, row: 5 };
        let blocked = vec![Hex { col: 1, row: 5 }];
        let path = hex_path(from, to, &blocked).expect("a detour exists");
        assert!(
            !path.contains(&Hex { col: 1, row: 5 }),
            "blocked hex in path"
        );
        assert_eq!(path.last(), Some(&to));
        // Frozen from the engine (detour = 2 extra hops on this grid).
        assert_eq!(path.len(), 4);
        // Every hop must touch its predecessor — no illegal jumps.
        // (Also verified pairwise against `hex_neighbors`.)
        let mut cur = from;
        for hex in &path {
            assert!(
                hex_neighbors(cur).contains(hex),
                "disconnected hop to {hex:?}"
            );
            cur = *hex;
        }
    }

    #[test]
    fn hex_path_rejects_a_blocked_destination() {
        // Battle-board strictness: two stacks never share a hex (issue #10).
        assert_eq!(
            hex_path(
                Hex { col: 0, row: 0 },
                Hex { col: 1, row: 0 },
                &[Hex { col: 1, row: 0 }]
            ),
            None
        );
    }
}

#[cfg(test)]
mod spell_tests {
    use super::*;
    use crate::game::SpellKind;

    /// M19-T2: `Raise` is the one effect that aims at a stack that was wiped —
    /// it comes back with the hit points the spell gives, and it rejoins the
    /// queue at the next rebuild (it does not take a turn it never had).
    #[test]
    fn bedrock_raises_a_wiped_stack() {
        let mut b = Battle::new(
            parse_army("10 riflemen; 5 archers"),
            parse_army("10 raiders"),
        );
        b.set_spells(0, &[SpellKind::Bedrock]).unwrap();
        b.set_mana(0, 20, 20).unwrap();
        let pos = b
            .stacks
            .iter()
            .find(|s| s.unit.kind == "riflemen")
            .unwrap()
            .pos;
        let idx = b
            .stacks
            .iter()
            .position(|s| s.unit.kind == "riflemen")
            .unwrap();
        b.stacks[idx].pool = 0;
        b.stacks[idx].count = 0;

        b.cast_spell(0, "bedrock", pos)
            .expect("a raise may aim at a wiped stack");

        assert_eq!(b.stacks[idx].pool, 40, "bedrock's base hit points");
        assert_eq!(b.stacks[idx].count, 4, "40 hp of 10-hp riflemen");
    }

    /// M19-T4: the book is the ONLY price source now — the battle payload the
    /// client receives no longer carries the M12 flat prices.
    #[test]
    fn the_battle_view_drops_the_flat_prices() {
        let b = Battle::new(parse_army("10 riflemen"), parse_army("10 raiders"));
        let json = serde_json::to_string(&b.view(0)).unwrap();
        assert!(!json.contains("spell_cost"), "spell_cost is gone: {json}");
        assert!(!json.contains("buff_cost"), "buff_cost is gone: {json}");
        assert!(json.contains("your_spells"), "the book still rides: {json}");
    }

    /// M19-T4: a map spell may sit in the book but never resolves on the board.
    #[test]
    fn a_map_spell_is_refused_on_the_board() {
        let mut b = Battle::new(parse_army("10 riflemen"), parse_army("10 raiders"));
        b.set_spells(0, &[SpellKind::FarSight]).unwrap();
        b.set_mana(0, 10, 10).unwrap();
        let pos = b.stacks[1].pos;
        assert_eq!(
            b.cast_spell(0, "far_sight", pos),
            Err(BattleReject::UnknownSpell)
        );
    }
}
