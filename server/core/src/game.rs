//! The adventure slice rules: a 36x36 map, one hero per player, movement,
//! resource pickup, auto-resolved deterministic combat.
//! Turn cycles land with their failing tests (next tracer bullet).

use serde::{Deserialize, Serialize};

/// The adventure grid (M13-T1). The map grew outward from the 16x16 slice:
/// the home region keeps its pinned anchors and wilds are generated beyond it.
pub const MAP_W: u8 = 36;
pub const MAP_H: u8 = 36;

/// The 16x16 grid the world grew out of: the home region keeps its layout, and
/// a snapshot written before the dims existed was cut from exactly this size.
pub const HOME_SIZE: u8 = 16;

/// Flat index of a tile in `Match::terrain` (and in the view's terrain and
/// `seen` strings, which are x-major): `x * MAP_W + y`.
pub fn tile_index(x: u8, y: u8) -> usize {
    x as usize * MAP_W as usize + y as usize
}

/// HoMM3 fog (M13-T3): sight is a Chebyshev radius of five tiles around the
/// hero and around every town it owns. The client mirrors this constant.
pub const HERO_SIGHT: u8 = 5;
/// M13-T2: HoMM3 movement scale — integer points per tile, so an eight-way
/// step needs no fractions anywhere in the core.
pub const CLEAR_COST: u16 = 100;
pub const ROUGH_COST: u16 = 125;
pub const ROAD_COST: u16 = 75;
/// M17-T3: rough ground for pathfinding rank 1 / 2 / 3 (index = rank - 1);
/// rank 0 climbs the plain `ROUGH_COST`.
pub const PATHFINDING_ROUGH: [u16; 3] = [115, 110, 105];
/// A diagonal costs 141% of its destination tile (HoMM3's 1.41, rounded).
pub const DIAGONAL_PCT: u16 = 141;

/// HoMM3's daily allowance, set by the hero's SLOWEST stack: 0 => 1300 through
/// 11+ => 2000. Points never carry over. An army-less hero gets the maximum.
pub fn movement_allowance(slowest_speed: u16) -> u16 {
    const TABLE: [u16; 12] = [
        1300, 1360, 1430, 1500, 1560, 1630, 1700, 1760, 1830, 1900, 1960, 2000,
    ];
    TABLE.get(slowest_speed as usize).copied().unwrap_or(2000)
}

/// M17-T3: rough ground a hero with this pathfinding rank walks on.
fn rough_cost(pathfinding: u8) -> u16 {
    if pathfinding == 0 {
        ROUGH_COST
    } else {
        PATHFINDING_ROUGH[usize::from(pathfinding.min(MAX_SKILL_RANK)) - 1]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pos {
    pub x: u8,
    pub y: u8,
}

/// Where the two players and their towns start. Player 2 keeps the old
/// south-east corner of the home region; symmetric starts need designed maps.
pub const P1_START: Pos = Pos { x: 0, y: 0 };
pub const P2_START: Pos = Pos { x: 15, y: 15 };

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Resource {
    Scrap,
    Cells,
    Components,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unit {
    pub hp: u16,
    pub attack: u8,
    pub defense: u8,
    /// Average hit points dealt per unit each round (M1 simplification).
    pub damage: u16,
    /// Hexes this unit may walk on the battle board each of its turns (M2).
    pub speed: u16,
    /// Ranged units shoot from any distance without retaliation (M2).
    pub ranged: bool,
    pub kind: &'static str,
}

/// M1/M2 units: riflemen (player), archers (ranged), raiders + wolves (neutrals).
pub const RIFLEMAN: Unit = Unit {
    hp: 10,
    attack: 3,
    defense: 3,
    damage: 2,
    speed: 4,
    ranged: false,
    kind: "riflemen",
};
pub const ARCHER: Unit = Unit {
    hp: 8,
    attack: 3,
    defense: 2,
    damage: 2,
    speed: 3,
    ranged: true,
    kind: "archers",
};
pub const RAIDER: Unit = Unit {
    hp: 10,
    attack: 2,
    defense: 2,
    damage: 1,
    speed: 4,
    ranged: false,
    kind: "raiders",
};
pub const WOLF: Unit = Unit {
    hp: 10,
    attack: 2,
    defense: 1,
    damage: 1,
    speed: 5,
    ranged: false,
    kind: "wolves",
};

/// M10-T2: wasteland variety — fast fragile foragers and a slow wall.
pub const SCAVENGER: Unit = Unit {
    hp: 8,
    attack: 3,
    defense: 1,
    damage: 2,
    speed: 5,
    ranged: false,
    kind: "scavengers",
};
pub const GHOUL: Unit = Unit {
    hp: 14,
    attack: 2,
    defense: 3,
    damage: 1,
    speed: 2,
    ranged: false,
    kind: "ghouls",
};

// M21-T1: the upgraded half of the ladder. Same six stacks, ~35 % stronger —
// the numbers are the balance and the upgrade test pins them.
pub const VETERAN: Unit = Unit {
    hp: 14,
    attack: 4,
    defense: 4,
    damage: 3,
    speed: 4,
    ranged: false,
    kind: "veterans",
};
pub const MARKSMAN: Unit = Unit {
    hp: 10,
    attack: 4,
    defense: 3,
    damage: 3,
    speed: 3,
    ranged: true,
    kind: "marksmen",
};
pub const MARAUDER: Unit = Unit {
    hp: 14,
    attack: 3,
    defense: 3,
    damage: 2,
    speed: 5,
    ranged: false,
    kind: "marauders",
};
pub const STALKER: Unit = Unit {
    hp: 10,
    attack: 4,
    defense: 2,
    damage: 3,
    speed: 6,
    ranged: false,
    kind: "stalkers",
};
pub const DIRE_WOLF: Unit = Unit {
    hp: 14,
    attack: 3,
    defense: 2,
    damage: 2,
    speed: 6,
    ranged: false,
    kind: "dire wolves",
};
pub const REVENANT: Unit = Unit {
    hp: 20,
    attack: 3,
    defense: 4,
    damage: 2,
    speed: 2,
    ranged: false,
    kind: "revenants",
};

// M29-T1: rungs four and five, one per faction. The numbers are the balance.
pub const SENTINEL: Unit = Unit {
    hp: 22,
    attack: 5,
    defense: 6,
    damage: 4,
    speed: 4,
    ranged: false,
    kind: "sentinels",
};
pub const WARDEN: Unit = Unit {
    hp: 30,
    attack: 6,
    defense: 7,
    damage: 6,
    speed: 4,
    ranged: false,
    kind: "wardens",
};
pub const BRUTE: Unit = Unit {
    hp: 26,
    attack: 6,
    defense: 4,
    damage: 5,
    speed: 3,
    ranged: false,
    kind: "brutes",
};
pub const HIVE_LORD: Unit = Unit {
    hp: 34,
    attack: 7,
    defense: 5,
    damage: 7,
    speed: 3,
    ranged: false,
    kind: "hive lords",
};

// M29-T3: the forge halves of rungs four and five.
pub const PRAETORIAN: Unit = Unit {
    hp: 26,
    attack: 6,
    defense: 8,
    damage: 5,
    speed: 4,
    ranged: false,
    kind: "praetorians",
};
pub const CASTELLAN: Unit = Unit {
    hp: 36,
    attack: 7,
    defense: 9,
    damage: 8,
    speed: 4,
    ranged: false,
    kind: "castellans",
};
pub const BERSERKER: Unit = Unit {
    hp: 30,
    attack: 7,
    defense: 5,
    damage: 6,
    speed: 4,
    ranged: false,
    kind: "berserkers",
};
pub const BROOD_QUEEN: Unit = Unit {
    hp: 40,
    attack: 8,
    defense: 6,
    damage: 8,
    speed: 3,
    ranged: false,
    kind: "brood queens",
};

/// M22-T3: what an upgraded creature DOES. The base six stay plain — that is
/// what the forge buys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ability {
    /// veterans: outruns its speed band, so it acts first among equals.
    FirstStrike,
    /// marksmen: a shot ignores the target's defense marks.
    Pierce,
    /// marauders: a won battle pays `10 × count` scrap on top of the loot.
    Pillage,
    /// stalkers: the first melee blow against it each round misses.
    Evade,
    /// dire wolves: two blows per melee attack, one retaliation.
    DoubleStrike,
    /// revenants: heals half of what it deals, up to its deployment pool.
    Drain,
    /// M29-T3 praetorians: +2 defense while it stands its ground.
    Steadfast,
    /// M29-T3 castellans: the first blow each round is halved.
    Aegis,
    /// M29-T3 berserkers: +50 % damage once it is below half its pool.
    Frenzy,
    /// M29-T3 brood queens: regrows a tenth of its stack at every round.
    Spawn,
}

/// M22-T3: the ONE ability table, and the short name the view and the log share.
pub fn unit_ability(kind: &str) -> Option<Ability> {
    Some(match kind {
        "veterans" => Ability::FirstStrike,
        "marksmen" => Ability::Pierce,
        "marauders" => Ability::Pillage,
        "stalkers" => Ability::Evade,
        "dire wolves" => Ability::DoubleStrike,
        "revenants" => Ability::Drain,
        "praetorians" => Ability::Steadfast,
        "castellans" => Ability::Aegis,
        "berserkers" => Ability::Frenzy,
        "brood queens" => Ability::Spawn,
        _ => return None,
    })
}

/// What the HUD prints — one word, no punctuation.
pub fn ability_name(ability: Ability) -> &'static str {
    match ability {
        Ability::FirstStrike => "first strike",
        Ability::Pierce => "pierce",
        Ability::Pillage => "pillage",
        Ability::Evade => "evade",
        Ability::DoubleStrike => "double strike",
        Ability::Drain => "drain",
        Ability::Steadfast => "steadfast",
        Ability::Aegis => "aegis",
        Ability::Frenzy => "frenzy",
        Ability::Spawn => "spawn",
    }
}

/// M21-T1: the ONE upgrade table — a kind the forge can turn, and what it turns
/// into. `None` for a kind that is already upgraded (there is no second tier).
pub fn unit_upgrade(kind: &str) -> Option<Unit> {
    Some(match kind {
        "riflemen" => VETERAN,
        "archers" => MARKSMAN,
        "raiders" => MARAUDER,
        "scavengers" => STALKER,
        "wolves" => DIRE_WOLF,
        "ghouls" => REVENANT,
        "sentinels" => PRAETORIAN,
        "wardens" => CASTELLAN,
        "brutes" => BERSERKER,
        "hive lords" => BROOD_QUEEN,
        _ => return None,
    })
}

/// M21-T1: what ONE creature costs to upgrade — a premium over its shop price,
/// so turning a day-1 stack is a real investment (one table, like the rest).
pub fn upgrade_price(kind: &str) -> Option<u16> {
    Some(match kind {
        "riflemen" | "raiders" => 40,
        "archers" | "scavengers" => 70,
        "wolves" | "ghouls" => 120,
        "sentinels" | "brutes" => 200,
        "wardens" | "hive lords" => 400,
        _ => return None,
    })
}

/// M17-T2: the four primary stats a level-up can offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Stat {
    Attack,
    Defense,
    Power,
    Knowledge,
}

impl Stat {
    fn from_index(i: u64) -> Stat {
        match i % 4 {
            0 => Stat::Attack,
            1 => Stat::Defense,
            2 => Stat::Power,
            _ => Stat::Knowledge,
        }
    }
}

/// M17-T3: HoMM3's secondary skills — the four levers of the adventure map,
/// one helper each (the daily allowance, the step cost, the sight ring, the
/// mana the day hands back).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SkillKind {
    Logistics,
    Pathfinding,
    Scouting,
    Mysticism,
}

pub const ALL_SKILLS: [SkillKind; 4] = [
    SkillKind::Logistics,
    SkillKind::Pathfinding,
    SkillKind::Scouting,
    SkillKind::Mysticism,
];

/// Three ranks, like HoMM3's basic/advanced/expert.
pub const MAX_SKILL_RANK: u8 = 3;

/// One learned skill and the rank it stands on (1..=3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skill {
    pub kind: SkillKind,
    pub rank: u8,
}

/// M17-T2/T3: what a level-up offers — a primary stat or a skill rank.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Offer {
    Stat { stat: Stat },
    Skill { skill: SkillKind, rank: u8 },
}

/// M17-T2: one level crossed and waiting for the player's pick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelUpOffer {
    pub level: u16,
    pub options: [Offer; 2],
}

/// FNV-1a over the hero's own identity (name + xp + level): the core stays free
/// of `rand`, the suite is reproducible, and two heroes of the same seat still
/// diverge because their names and XP differ.
fn hero_hash(name: &str, xp: u64, level: u16) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let bytes = name
        .bytes()
        .chain(xp.to_le_bytes())
        .chain(u64::from(level).to_le_bytes());
    for b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// The two stats a level-up offers. The offset is 1..=3, so the pair is always
/// distinct.
fn stat_pair(h: u64) -> [Stat; 2] {
    let first = h % 4;
    let offset = 1 + (h >> 17) % 3;
    [
        Stat::from_index(first),
        Stat::from_index((first + offset) % 4),
    ]
}

/// M17-T3: one level-up in three offers a skill in place of the second stat
/// (HoMM3 weights skills below stats). The kind is drawn from those still below
/// rank 3 — a maxed skill never comes back — and the offer carries the rank the
/// pick would bring it to.
fn levelup_options(hero: &Hero, level: u16) -> [Offer; 2] {
    let h = hero_hash(&hero.name, hero.xp, level);
    let [first, second] = stat_pair(h);
    let second = match (h >> 33) % 3 {
        0 => {
            let open: Vec<SkillKind> = ALL_SKILLS
                .iter()
                .copied()
                .filter(|k| hero.skill_rank(*k) < MAX_SKILL_RANK)
                .collect();
            match open.get((h >> 7) as usize % open.len().max(1)) {
                Some(kind) => Offer::Skill {
                    skill: *kind,
                    rank: hero.skill_rank(*kind) + 1,
                },
                None => Offer::Stat { stat: second },
            }
        }
        _ => Offer::Stat { stat: second },
    };
    [Offer::Stat { stat: first }, second]
}

/// M18-T1: what a hero can find on the road. Three kinds to start; T2 gives
/// each one a lever to pull.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactKind {
    SwiftBoots,
    OiledBlade,
    ChargedCell,
}

pub const ALL_ARTIFACTS: [ArtifactKind; 3] = [
    ArtifactKind::SwiftBoots,
    ArtifactKind::OiledBlade,
    ArtifactKind::ChargedCell,
];

/// M18-T1: the bag's size — six chips fit the hero panel, and HoMM3's own
/// sixteen-slot window is a milestone of its own.
pub const MAX_ARTIFACTS: usize = 6;

/// M18-T2: what one artefact does, in the numbers the hero's levers already
/// speak (movement points, the battle's attack/defense, spell points).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ArtifactBonus {
    pub movement: u16,
    pub attack: i32,
    pub defense: i32,
    pub mana: u16,
    /// M22-T1: good boots lift the march — spirits, not steps.
    pub morale: i8,
}

/// M18-T2: ONE table — the display name the Gherkin and the client share, and the
/// numbers each kind adds. An artefact lands in a lever by being HERE, never by a
/// branch somewhere else.
pub fn artifact_spec(kind: ArtifactKind) -> (&'static str, ArtifactBonus) {
    match kind {
        ArtifactKind::SwiftBoots => (
            "swift boots",
            ArtifactBonus {
                movement: 300,
                morale: 1,
                ..ArtifactBonus::default()
            },
        ),
        ArtifactKind::OiledBlade => (
            "oiled blade",
            ArtifactBonus {
                attack: 1,
                defense: 1,
                ..ArtifactBonus::default()
            },
        ),
        ArtifactKind::ChargedCell => (
            "charged cell",
            ArtifactBonus {
                mana: 4,
                ..ArtifactBonus::default()
            },
        ),
    }
}

/// M19-T1: the four schools of magic — HoMM3's air/water/earth/fire under our
/// own names. Every spell belongs to exactly one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum School {
    Storm,
    Ember,
    Dust,
    Tide,
}

pub const ALL_SCHOOLS: [School; 4] = [School::Storm, School::Ember, School::Dust, School::Tide];

/// M19-T1: who a spell may aim at; the board validates against this instead of
/// naming spells one by one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TargetClass {
    Enemy,
    Friend,
    AllEnemies,
    AllFriends,
    /// Either side — `dispel` cleans whoever it is aimed at.
    Any,
    /// M19-T4: no stack at all — the spell is cast on the ADVENTURE map.
    Map,
}

/// M19-T1: what a spell does on the board. `per_power` is per point of power
/// ABOVE 1, the shape the M12 burst pinned (10 hp at power 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SpellEffect {
    Damage {
        base: u16,
        per_power: u16,
    },
    DamageAll {
        base: u16,
        per_power: u16,
    },
    Heal {
        base: u16,
        per_power: u16,
    },
    HealAll {
        base: u16,
        per_power: u16,
    },
    Raise {
        base: u16,
        per_power: u16,
    },
    Attack(i32),
    Defense(i32),
    Dispel,
    /// M19-T4: an ADVENTURE spell — it never touches the board, so its battle
    /// arm is a reject. `tile` says whether the cast aims at a map tile.
    Adventure {
        tile: bool,
    },
}

/// M19-T1: the fourteen battle spells of the book, three levels per school.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpellKind {
    StaticBurst,
    Overcharge,
    Tempest,
    Stormfront,
    Spark,
    Meltdown,
    Inferno,
    StoneSkin,
    Sinkhole,
    Dispel,
    Bedrock,
    Mend,
    Undertow,
    Deluge,
    // M19-T4: the two adventure spells ride the same table.
    TownPortal,
    FarSight,
}

pub const ALL_SPELLS: [SpellKind; 16] = [
    SpellKind::StaticBurst,
    SpellKind::Overcharge,
    SpellKind::Tempest,
    SpellKind::Stormfront,
    SpellKind::Spark,
    SpellKind::Meltdown,
    SpellKind::Inferno,
    SpellKind::StoneSkin,
    SpellKind::Sinkhole,
    SpellKind::Dispel,
    SpellKind::Bedrock,
    SpellKind::Mend,
    SpellKind::Undertow,
    SpellKind::Deluge,
    SpellKind::TownPortal,
    SpellKind::FarSight,
];

/// M19-T1: one row of the book. `name` is the wire/Gherkin name (it equals the
/// serde name of the kind), and it is the ONE place a spell's price, school,
/// level and effect live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpellSpec {
    pub name: &'static str,
    pub school: School,
    pub level: u8,
    pub cost: u16,
    pub target: TargetClass,
    pub effect: SpellEffect,
}

pub fn spell_spec(kind: SpellKind) -> SpellSpec {
    use SpellEffect as E;
    use TargetClass as T;
    let (name, school, level, cost, target, effect) = match kind {
        SpellKind::StaticBurst => (
            "static_burst",
            School::Storm,
            1,
            5,
            T::Enemy,
            E::Damage {
                base: 10,
                per_power: 5,
            },
        ),
        SpellKind::Overcharge => ("overcharge", School::Storm, 1, 3, T::Friend, E::Attack(3)),
        SpellKind::Tempest => (
            "tempest",
            School::Storm,
            2,
            8,
            T::Enemy,
            E::Damage {
                base: 20,
                per_power: 8,
            },
        ),
        SpellKind::Stormfront => (
            "stormfront",
            School::Storm,
            3,
            12,
            T::AllEnemies,
            E::DamageAll {
                base: 12,
                per_power: 4,
            },
        ),
        SpellKind::Spark => (
            "spark",
            School::Ember,
            1,
            4,
            T::Enemy,
            E::Damage {
                base: 8,
                per_power: 3,
            },
        ),
        SpellKind::Meltdown => ("meltdown", School::Ember, 2, 6, T::Enemy, E::Defense(-3)),
        SpellKind::Inferno => (
            "inferno",
            School::Ember,
            3,
            12,
            T::Enemy,
            E::Damage {
                base: 30,
                per_power: 12,
            },
        ),
        SpellKind::StoneSkin => ("stone_skin", School::Dust, 1, 3, T::Friend, E::Defense(3)),
        SpellKind::Sinkhole => (
            "sinkhole",
            School::Dust,
            2,
            8,
            T::Enemy,
            E::Damage {
                base: 18,
                per_power: 6,
            },
        ),
        SpellKind::Dispel => ("dispel", School::Dust, 2, 5, T::Any, E::Dispel),
        SpellKind::Bedrock => (
            "bedrock",
            School::Dust,
            3,
            12,
            T::Friend,
            E::Raise {
                base: 40,
                per_power: 10,
            },
        ),
        SpellKind::Mend => (
            "mend",
            School::Tide,
            1,
            3,
            T::Friend,
            E::Heal {
                base: 15,
                per_power: 5,
            },
        ),
        SpellKind::Undertow => ("undertow", School::Tide, 2, 6, T::Enemy, E::Attack(-3)),
        SpellKind::Deluge => (
            "deluge",
            School::Tide,
            3,
            12,
            T::AllFriends,
            E::HealAll {
                base: 10,
                per_power: 4,
            },
        ),
        // M19-T4: the adventure pair. HoMM3's town portal is earth, far sight air;
        // here dust and storm. Neither is ever cast on the battle board.
        SpellKind::TownPortal => (
            "town_portal",
            School::Dust,
            3,
            10,
            T::Map,
            E::Adventure { tile: false },
        ),
        SpellKind::FarSight => (
            "far_sight",
            School::Storm,
            1,
            3,
            T::Map,
            E::Adventure { tile: true },
        ),
    };
    SpellSpec {
        name,
        school,
        level,
        cost,
        target,
        effect,
    }
}

/// M19-T3: the highest mage guild a town holds — 0 when it has none. The guild's
/// LEVEL is the ceiling on what a visiting hero can learn.
pub fn guild_level(t: &Town) -> u8 {
    if t.buildings.contains(&"mage_guild_3") {
        3
    } else if t.buildings.contains(&"mage_guild_2") {
        2
    } else if t.buildings.contains(&"mage_guild") {
        1
    } else {
        0
    }
}

/// M19-T1: the wire carries spell NAMES, so the board resolves them here.
pub fn spell_by_name(name: &str) -> Option<SpellKind> {
    ALL_SPELLS
        .iter()
        .copied()
        .find(|k| spell_spec(*k).name == name)
}

/// One kind+count entry of a hero's army (one stack per kind, duplicates merge).
#[derive(Debug, Clone, PartialEq)]
pub struct HeroStack {
    pub unit: Unit,
    pub count: u16,
}

#[derive(Debug, Clone)]
pub struct Hero {
    pub name: String,
    pub owner: u8,
    pub pos: Pos,
    pub movement_points: u16,
    pub army: Vec<HeroStack>,
    /// M12: spell points. Refilled to `mana_max(knowledge)` at the day rollover.
    pub mana: u16,
    /// Battle wins: +1 XP per 10 hit points the loser deployed (issue #38).
    pub xp: u64,
    /// 1, +1 per threshold crossed. Levels no longer hand out a flat bonus:
    /// they raise the primary stats below (M17-T1).
    pub level: u16,
    /// M17-T1: HoMM3's four primary stats. Attack and defense add to every
    /// friendly stack on the battle board, power scales the hero's spell damage
    /// and knowledge caps its spell points. Seeded at 0/0/1/1: a hero at level 1
    /// must leave the unit's own coefficients untouched (the M2 pins).
    pub attack: u8,
    pub defense: u8,
    pub power: u8,
    pub knowledge: u8,
    /// M17-T3: learned secondary skills, one entry per kind, rank 1..=3.
    pub skills: Vec<Skill>,
    /// M18-T1: what the hero picked up on the road, capped at `MAX_ARTIFACTS`.
    pub artifacts: Vec<ArtifactKind>,
    /// M30-T3: the war machines this hero carries (one of each at most).
    pub machines: Vec<MachineKind>,
    /// M19-T1: the hero's book — the spells it may cast. Seeded with the M12
    /// starter kit; the mage guild teaches the rest (M19-T3).
    pub spells: Vec<SpellKind>,
    /// M17-T2: levels already crossed and still waiting for the player's pick.
    /// A double level-up queues two offers; the day rollover that ends the
    /// player's turn resolves what is left with each offer's first option.
    pub pending: Vec<LevelUpOffer>,
}

impl Hero {
    /// The points this hero's army buys per day: its slowest stack sets the
    /// pace, and logistics buys +10 / +20 / +30 % on top of it (M17-T3). ONE
    /// helper, because the spawn seed, the day rollover and the view all read it.
    pub fn daily_allowance(&self) -> u16 {
        let base = self
            .army
            .iter()
            .map(|s| s.unit.speed)
            .min()
            .map_or(2000, movement_allowance);
        // M18-T2: the boots add their flat points AFTER the percentage (HoMM3
        // applies artefact movement on top of the skill).
        base + base / 10 * u16::from(self.skill_rank(SkillKind::Logistics)) + self.bonus().movement
    }

    /// M17-T1: the (attack, defense, power) a battle seeds for this hero's side.
    /// M18-T2: the blade's points ride here, the ONE place a battle reads them.
    pub fn battle_stats(&self) -> (i32, i32, i32) {
        let bonus = self.bonus();
        (
            i32::from(self.attack) + bonus.attack,
            i32::from(self.defense) + bonus.defense,
            i32::from(self.power),
        )
    }

    /// M17-T3: the rank this hero holds in a skill; 0 when it never learned it.
    pub fn skill_rank(&self, kind: SkillKind) -> u8 {
        self.skills
            .iter()
            .find(|s| s.kind == kind)
            .map_or(0, |s| s.rank)
    }

    /// M18-T1: whether the hero found this artefact.
    pub fn carries(&self, kind: ArtifactKind) -> bool {
        self.artifacts.contains(&kind)
    }

    /// M18-T2: what the bag adds up to. A duplicate takes a slot but counts
    /// ONCE — the rule is one copy per kind, pinned by a scenario.
    pub fn bonus(&self) -> ArtifactBonus {
        ALL_ARTIFACTS.iter().filter(|k| self.carries(**k)).fold(
            ArtifactBonus::default(),
            |acc, k| {
                let (_, bonus) = artifact_spec(*k);
                ArtifactBonus {
                    movement: acc.movement + bonus.movement,
                    attack: acc.attack + bonus.attack,
                    defense: acc.defense + bonus.defense,
                    mana: acc.mana + bonus.mana,
                    morale: acc.morale + bonus.morale,
                }
            },
        )
    }

    /// M18-T2: the spell points this hero can hold — the knowledge cap plus the
    /// cell's headroom. EVERY cap read goes through here.
    pub fn mana_max(&self) -> u16 {
        mana_max(self.knowledge) + self.bonus().mana
    }

    /// M18-T1: puts an artefact in the bag. A duplicate still takes a slot but
    /// counts once (one copy of a kind is the rule until T2 says otherwise);
    /// a full bag refuses and the artefact stays on the map.
    pub fn take(&mut self, kind: ArtifactKind) -> bool {
        if self.artifacts.len() >= MAX_ARTIFACTS {
            return false;
        }
        self.artifacts.push(kind);
        true
    }

    /// M19-T1: whether the hero's book holds this spell.
    pub fn knows(&self, kind: SpellKind) -> bool {
        self.spells.contains(&kind)
    }

    /// M19-T1: adds a spell to the book. Learning the same one twice is a no-op
    /// (the guild re-teaches every visit).
    pub fn learn_spell(&mut self, kind: SpellKind) {
        if !self.knows(kind) {
            self.spells.push(kind);
        }
    }

    /// M17-T3: raises a skill one rank, capped at three.
    pub fn learn(&mut self, kind: SkillKind) {
        if let Some(s) = self.skills.iter_mut().find(|s| s.kind == kind) {
            s.rank = (s.rank + 1).min(MAX_SKILL_RANK);
        } else {
            self.skills.push(Skill { kind, rank: 1 });
        }
    }

    /// M17-T3: what the day's rollover hands back — the hero's cap plus
    /// mysticism's +2 / +4 / +6, the one surplus the cap itself does not model.
    pub fn daily_mana(&self) -> u16 {
        self.mana_max() + 2 * u16::from(self.skill_rank(SkillKind::Mysticism))
    }

    /// M17-T2: applies a picked level-up option.
    pub fn grant(&mut self, offer: Offer) {
        match offer {
            Offer::Stat { stat } => match stat {
                Stat::Attack => self.attack = self.attack.saturating_add(1),
                Stat::Defense => self.defense = self.defense.saturating_add(1),
                Stat::Power => self.power = self.power.saturating_add(1),
                Stat::Knowledge => self.knowledge = self.knowledge.saturating_add(1),
            },
            Offer::Skill { skill, .. } => self.learn(skill),
        }
    }

    /// The faction's starting profile: one stack of riflemen, the primary stats
    /// 0/0/1/1 and a full mana pool. ONE place builds a hero, so a new field
    /// cannot be missed by the spawn or by a hire (M17-T1).
    pub fn new(name: &str, owner: u8, pos: Pos) -> Self {
        let mut hero = Hero {
            name: name.to_string(),
            owner,
            pos,
            movement_points: 0,
            army: vec![HeroStack {
                unit: RIFLEMAN,
                count: 10,
            }],
            mana: mana_max(1),
            xp: 0,
            level: 1,
            attack: 0,
            defense: 0,
            power: 1,
            knowledge: 1,
            skills: vec![],
            artifacts: vec![],
            machines: vec![],
            // M19-T1: the M12 starter kit, so a fresh hero can still cast both.
            spells: vec![SpellKind::StaticBurst, SpellKind::Overcharge],
            pending: vec![],
        };
        hero.movement_points = hero.daily_allowance();
        hero
    }
}

#[derive(Debug, Clone)]
pub struct Pile {
    pub pos: Pos,
    pub resource: Resource,
    pub amount: u16,
}

/// M18-T1: an artefact waiting on the map. A separate list from `piles`: a pile
/// is a resource plus an amount, an artefact has no amount and the resource
/// branch must not grow a second head.
#[derive(Debug, Clone, Copy)]
pub struct MapArtifact {
    pub pos: Pos,
    pub artifact: ArtifactKind,
}

#[derive(Debug, Clone)]
pub struct NeutralStack {
    pub pos: Pos,
    /// What actually fights the encounter (and renders on the map, T2 #49).
    pub unit: Unit,
    pub count: u16,
}

/// Adventure tile classes: 100 / 125 (road 75) points per step, blocked
/// unrouteable (issue #39, M13-T2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Terrain {
    Clear,
    Rough,
    /// M13-T2: a paved path — cheaper than the terrain it crosses (HoMM3's 75).
    Road,
    Blocked,
}

#[derive(Debug, Clone)]
pub struct Town {
    pub owner: u8,
    pub pos: Pos,
    /// M24-T1: what this town's dwellings sell.
    pub faction: Faction,
    pub garrison: Vec<HeroStack>,
    pub buildings: Vec<&'static str>, // starts with the built-in Village Hall
    /// M11-T1: the building under construction (one per day, completed by the
    /// day rollover). The cost is committed at queue time.
    pub build_queue: Option<&'static str>,
    /// M14-T3: what the town's dwellings have in stock. Recruiting spends it
    /// and the first day of every week refills it (HoMM3 pools accumulate).
    pub available: Vec<HeroStack>,
}

impl Town {
    pub fn add_to_garrison(&mut self, unit_kind: &str, count: u16) {
        if count == 0 {
            return; // zero-count requests must not create phantom stacks
        }
        let unit = crate::battle::unit_kind(unit_kind);
        if let Some(e) = self.garrison.iter_mut().find(|e| e.unit.kind == unit.kind) {
            e.count = e.count.saturating_add(count); // a stack caps at 65,535 units
        } else {
            self.garrison.push(HeroStack { unit, count });
        }
    }

    /// M14-T3: same merge-by-kind rule as the garrison, for the dwelling pool.
    pub fn add_to_pool(&mut self, unit_kind: &str, count: u16) {
        if count == 0 {
            return;
        }
        let unit = crate::battle::unit_kind(unit_kind);
        if let Some(e) = self.available.iter_mut().find(|e| e.unit.kind == unit.kind) {
            e.count = e.count.saturating_add(count);
        } else {
            self.available.push(HeroStack { unit, count });
        }
    }
}

/// Cost table for one building: [(resource, amount), ...].
type BuildingCost = Vec<(Resource, u16)>;

/// One row of the creature ladder (M14-T2): the level that sets its weekly
/// growth, the cells it costs, and the dwelling that sells it. Growth follows
/// HoMM3's basic weekly growth (14 / 9 / 7 / 4 / 3 / 2 / 1 by level); the
/// 30 / 60 / 120 price ladder is ours, since HoMM3's gold prices have no
/// equivalent in a three-resource economy.
/// M26-T1: the market's rate — two of one resource buy one of another.
pub const TRADE_RATE: u16 = 2;

/// M24-T1: two towns, two lines. A town sells its faction's creatures and
/// nothing else — the cheapest way to make the two armies look different.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Faction {
    #[default]
    Settlers,
    Swarm,
}

impl Faction {
    pub fn name(self) -> &'static str {
        match self {
            Faction::Settlers => "settlers",
            Faction::Swarm => "swarm",
        }
    }
}

/// M24-T1: the ONE faction table for creatures — the base kinds and their
/// upgrades, nothing else.
pub fn faction_of_kind(kind: &str) -> Option<Faction> {
    Some(match kind {
        "riflemen" | "veterans" | "archers" | "marksmen" | "wolves" | "dire wolves"
        | "sentinels" | "praetorians" | "wardens" | "castellans" => Faction::Settlers,
        "raiders" | "marauders" | "scavengers" | "stalkers" | "ghouls" | "revenants" | "brutes"
        | "berserkers" | "hive lords" | "brood queens" => Faction::Swarm,
        _ => return None,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitTier {
    pub level: u8,
    pub growth: u16,
    pub price: u16,
    pub unlocks: Option<&'static str>,
}

/// A kind the catalog does not list costs nothing because it cannot be sold;
/// a kind listed with `unlocks: None` has no dwelling yet (NotUnlocked).
pub fn unit_tier(kind: &str) -> Option<UnitTier> {
    let (level, growth, price, unlocks) = match kind {
        "riflemen" => (1, 14, 30, Some("barracks")),
        "raiders" => (1, 14, 30, Some("barracks")),
        "archers" => (2, 9, 60, Some("archery_range")),
        "scavengers" => (2, 9, 60, Some("kennel")),
        "wolves" => (3, 7, 120, Some("den")),
        "ghouls" => (3, 7, 120, Some("crypt")),
        "sentinels" => (4, 4, 240, Some("foundry")),
        "brutes" => (4, 4, 240, Some("pit")),
        "wardens" => (5, 2, 480, Some("arsenal")),
        "hive lords" => (5, 2, 480, Some("spire")),
        _ => return None,
    };
    Some(UnitTier {
        level,
        growth,
        price,
        unlocks,
    })
}

/// M17-T1: a hero's spell-point cap follows its KNOWLEDGE stat (10 per point),
/// replacing the level-driven cap of M12.
pub fn mana_max(knowledge: u8) -> u16 {
    10u16.saturating_mul(u16::from(knowledge.max(1)))
}

/// The names a hired hero can take, in order; the first one nobody fields wins.
// M27-T1: a roster of three per seat needs room for six names.
pub const HERO_NAMES: [&str; 8] = [
    "Ash", "Bolt", "Cinder", "Dune", "Ember", "Flint", "Grit", "Harrow",
];

/// M15-T3: the next free hero name, so two seats never share one.
fn hero_name(players: &[Player]) -> &'static str {
    HERO_NAMES
        .iter()
        .find(|n| {
            !players
                .iter()
                .flat_map(|p| p.heroes.iter())
                .any(|h| h.name == **n)
        })
        .copied()
        .unwrap_or("Dune")
}

/// Every kind the catalog lists, in ladder order — the pool and the weekly
/// growth iterate this, so a new kind joins the ladder in `unit_tier` AND here.
pub fn unit_kinds() -> [&'static str; 8] {
    [
        "riflemen",
        "raiders",
        "archers",
        "scavengers",
        "wolves",
        "ghouls",
        "sentinels",
        "brutes",
    ]
}

/// M29-T1: the two rungs above the eight base kinds — a separate list so
/// `unit_kinds` keeps its "everything the pools stock" meaning.
pub fn unit_kinds_top() -> [&'static str; 2] {
    ["wardens", "hive lords"]
}

/// M15-T2: the fortification chain multiplies the weekly growth of every
/// dwelling the town owns (HoMM3: citadel x1.5, castle x2.0, in percent so the
/// arithmetic stays integral).
pub fn growth_pct(t: &Town) -> u16 {
    if t.buildings.contains(&"castle") {
        200
    } else if t.buildings.contains(&"citadel") {
        150
    } else {
        100
    }
}

/// M15-T2: what the walls add to the defending garrison's defence — our
/// stand-in for HoMM3's walls and moat until sieges get a battle board of
/// their own. It rides the same channel as a hero's level bonus.
pub fn defense_bonus(t: &Town) -> i32 {
    if t.buildings.contains(&"castle") {
        6
    } else if t.buildings.contains(&"citadel") {
        4
    } else if t.buildings.contains(&"fort") {
        2
    } else {
        0
    }
}

/// M14-T3: one week of growth lands in the pool for the kinds `building`
/// sells, and each credit is reported so the log can show it.
fn stock_dwelling(t: &mut Town, building: &str, events: &mut Vec<Event>) {
    let pct = growth_pct(t);
    for kind in unit_kinds() {
        // M24-T1: a dwelling only stocks its town's line.
        if faction_of_kind(kind) != Some(t.faction) {
            continue;
        }
        if let Some(tier) = unit_tier(kind) {
            if tier.unlocks == Some(building) {
                let amount = tier.growth * pct / 100;
                t.add_to_pool(kind, amount);
                events.push(Event::Growth {
                    player: t.owner,
                    kind: kind.to_string(),
                    count: amount,
                });
            }
        }
    }
}

/// Daily cell income a town produces from its hall tier (issue #18). Each
/// tier DOUBLES the one below (M14-T1): HoMM3 pays 500/1000/2000/4000 gold,
/// so its capital is worth eight villages, not five.
/// M20-T1: what a seat's mines bring in each day of one resource.
pub fn mine_income(mines: &[Mine], owner: u8, resource: Resource) -> u16 {
    mines
        .iter()
        .filter(|m| m.owner == Some(owner) && m.resource == resource)
        .map(|m| m.amount)
        .fold(0u16, |acc, a| acc.saturating_add(a))
}

pub fn town_income(t: &Town) -> u16 {
    if t.buildings.contains(&"capital") {
        800
    } else if t.buildings.contains(&"city_hall") {
        400
    } else if t.buildings.contains(&"town_hall") {
        200
    } else {
        100
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Intent {
    Move {
        hero: String,
        dest: Pos,
    },
    /// M17-T2: answer the current player's oldest pending level-up.
    ChooseLevelUp {
        pick: u8,
    },
    /// M20-T2: answer a found chest — 0 takes the scrap, 1 the experience.
    ChooseChest {
        pick: u8,
    },
    /// M25-T1: answer the arena — 0 sharpens attack, 1 defense.
    ChooseArena {
        pick: u8,
    },
    /// M25-T2: buy creatures at a flagged dwelling the hero stands on.
    RecruitAt {
        pos: Pos,
        count: u16,
    },
    /// M30-T3: the blacksmith sells a machine to the hero standing in town.
    BuyMachine {
        kind: String,
    },
    /// M27-T2: two heroes on one tile trade a stack.
    HandOff {
        from: String,
        to: String,
        kind: String,
        count: u16,
    },
    /// M26-T1: the market's rate — two of `give` buy `amount` of `take`.
    Trade {
        give: Resource,
        take: Resource,
        amount: u16,
    },
    /// M19-T4: cast a spell on the ADVENTURE map.
    CastAdventure {
        spell: String,
        target: Option<Pos>,
    },
    EndTurn,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Event {
    HeroMoved {
        hero: String,
        walked: Vec<Pos>,
        mp_left: u16,
    },
    PickedUp {
        owner: u8,
        resource: Resource,
        amount: u16,
        at: Pos,
    },
    /// M18-T1: the walk picked an artefact up.
    ArtifactFound {
        owner: u8,
        artifact: ArtifactKind,
        at: Pos,
    },
    CombatResolved {
        at: Pos,
        attacker_won: bool,
        attacker_survivors: u16,
        neutral_survivors: u16,
    },
    HeroLost {
        hero: String,
    },
    PlayerEliminated {
        player: u8,
    },
    /// A hero crossed a level threshold (issue #38).
    HeroLeveledUp {
        hero: String,
        level: u16,
    },
    /// M17-T2: a level-up's option was granted (the player's pick, or the first
    /// option when the turn ended with the offer unanswered).
    LevelUpChosen {
        hero: String,
        offer: Offer,
    },
    MovementReset,
    TurnStarted {
        player: u8,
    },
    GameOver {
        winner: u8,
    },
    /// M3: the walk reached a defender — the transport opens a tactical battle.
    EncounterPending {
        pos: Pos,
        #[serde(rename = "encounterKind")]
        kind: EncounterKind,
    },
    /// M15-T1: a town changed hands.
    TownCaptured {
        pos: Pos,
        player: u8,
    },
    /// M15-T3: a town hired its owner a new hero.
    HeroHired {
        player: u8,
        hero: String,
    },
    /// M14-T3: a dwelling's weekly growth landed in the town's pool.
    Growth {
        player: u8,
        kind: String,
        count: u16,
    },
    /// M3: town income credited at the day rollover; M20-T1 adds the mines'
    /// share of the other two resources.
    Income {
        player: u8,
        cells: u16,
        #[serde(default)]
        scrap: u16,
        #[serde(default)]
        components: u16,
    },
    /// M11-T1: a queued town building completed at the day rollover.
    BuildingBuilt {
        player: u8,
        building: String,
    },
    /// M19-T3: the town's mage guild taught the hero a spell.
    SpellLearned {
        player: u8,
        spell: SpellKind,
    },
    /// M21-T1: the forge turned a stack into its upgraded kind.
    Upgraded {
        player: u8,
        from: String,
        to: String,
        count: u16,
    },
    /// M20-T3: the pass opened.
    GuardPostBreached {
        pos: Pos,
        player: u8,
    },
    /// M20-T2: a chest was found (and is waiting on the pick).
    ChestFound {
        player: u8,
        pos: Pos,
        scrap: u16,
        xp: u64,
    },
    /// M20-T2: the pick was taken — 0 scrap, 1 experience.
    /// M28-T1: the scenario's goal was met.
    ObjectiveMet {
        player: u8,
        why: String,
    },
    /// M28-T1: the clock ran out and the score decided it.
    OutOfTime {
        winner: u8,
    },
    /// M30-T3: a machine joined the hero's kit.
    MachineBought {
        player: u8,
        kind: String,
    },
    /// M27-T2: a stack changed hero hands.
    HandedOff {
        player: u8,
        from: String,
        to: String,
        kind: String,
        count: u16,
    },
    /// M26-T1: the market moved one resource into another.
    Traded {
        player: u8,
        give: Resource,
        take: Resource,
        amount: u16,
    },
    /// M25-T2: the guards fell and the dwelling changed hands.
    DwellingTaken {
        player: u8,
        pos: Pos,
        kind: String,
    },
    DwellingRecruited {
        player: u8,
        pos: Pos,
        kind: String,
        count: u16,
    },
    /// M25-T1: the stone paid its thousand points.
    StoneLearned {
        player: u8,
        pos: Pos,
    },
    /// M25-T1: the arena is waiting for an answer.
    ArenaFound {
        player: u8,
        pos: Pos,
    },
    ArenaChosen {
        player: u8,
        pick: u8,
    },
    ChestChosen {
        player: u8,
        pick: u8,
    },
    /// M20-T1: a mine changed hands.
    MineCaptured {
        pos: Pos,
        player: u8,
        resource: Resource,
        amount: u16,
    },
    /// M19-T4: an adventure spell went off on the map.
    AdventureCast {
        player: u8,
        spell: SpellKind,
        at: Option<Pos>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EncounterKind {
    NeutralStack,
    EnemyHero,
    /// M15-T1: a foreign town holding a garrison — a siege.
    EnemyTown,
    /// M20-T3: an unbreached guard post holding the pass.
    GuardPost,
    /// M25-T2: a neutral dwelling still holding its guards.
    Dwelling,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Reject {
    UnknownHero,
    NotYourTurn,
    NoPath,
    NotEnoughMovement,
    /// A coordinate outside the map grid (#39 review).
    OutOfBounds,
    UnknownBuilding,
    AlreadyBuilt,
    MissingPrerequisite,
    /// M11-T1: a build is already under construction this day.
    QueueBusy,
    NotEnoughResources,
    UnknownUnit,
    NotUnlocked,
    /// M14-T3: the dwelling's pool holds fewer creatures than the request.
    NotAvailable,
    /// M24-T1: this town's faction does not sell that kind at all.
    ForeignFaction,
    /// M11-T2: the hero is not standing in its own town.
    NotInTown,
    /// M15-T3: the seat owns no town, so there is nowhere to hire a hero.
    NoTown,
    /// M15-T3: the seat already fields a hero.
    HasHero,
    /// M27-T1: the seat's roster is full.
    HeroCap,
    /// M27-T2: the two heroes are not standing together.
    NotTogether,
    /// M11-T2: a 7-stack army with no stack of that kind to merge into.
    ArmyFull,
    /// M17-T2: no level-up is waiting for a pick.
    NoPendingLevelUp,
    /// M17-T2: the pick is not one of the two offered options.
    BadPick,
    /// M19-T4: the spell exists in no table, or is not the kind the cast needs.
    UnknownSpell,
    /// M19-T4: the hero cannot pay the spell's price.
    NotEnoughMana,
    /// M20-T2: no chest is waiting for a pick.
    NoPendingChest,
    /// M25-T1: no arena is asking this seat anything.
    NoPendingArena,
    /// M25-T2: this dwelling is not yours (yet).
    NotFlagged,
    /// M26-T1: a trade has to change the resource.
    SameResource,
    /// M25-T2: the hero is not standing on the dwelling.
    NotAtDwelling,
    GameOver,
}

#[derive(Debug)]
pub struct Player {
    pub id: u8,
    /// M24-T1: the line this seat plays.
    pub faction: Faction,
    pub scrap: u16,
    pub cells: u16,
    pub components: u16,
    pub alive: bool,
    /// M27-T1: the seat's roster — up to `MAX_HEROES`, addressed by name.
    pub heroes: Vec<Hero>,
}

/// M30: the war machines a hero can carry, one of each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MachineKind {
    Ballista,
    Catapult,
}

impl MachineKind {
    pub fn name(self) -> &'static str {
        match self {
            MachineKind::Ballista => "ballista",
            MachineKind::Catapult => "catapult",
        }
    }

    pub fn price(self) -> u16 {
        1500
    }
}

pub const ALL_MACHINES: [MachineKind; 2] = [MachineKind::Ballista, MachineKind::Catapult];

/// M27-T1: a seat fields a roster, not a pawn.
pub const MAX_HEROES: usize = 3;

impl Player {
    /// The seat's first hero — what every single-hero code path means.
    pub fn first_hero(&self) -> Option<&Hero> {
        self.heroes.first()
    }

    pub fn first_hero_mut(&mut self) -> Option<&mut Hero> {
        self.heroes.first_mut()
    }

    /// M27-T1: the hero with this name, if this seat owns it.
    pub fn hero(&self, name: &str) -> Option<&Hero> {
        self.heroes.iter().find(|h| h.name == name)
    }

    pub fn hero_mut(&mut self, name: &str) -> Option<&mut Hero> {
        self.heroes.iter_mut().find(|h| h.name == name)
    }

    pub fn stock(&self, resource: Resource) -> u16 {
        match resource {
            Resource::Scrap => self.scrap,
            Resource::Cells => self.cells,
            Resource::Components => self.components,
        }
    }

    pub fn has(&self, resource: Resource, amount: u16) -> bool {
        self.stock(resource) >= amount
    }

    /// Saturating charge (call only after `has`).
    pub fn charge(&mut self, resource: Resource, amount: u16) {
        match resource {
            Resource::Scrap => self.scrap = self.scrap.saturating_sub(amount),
            Resource::Cells => self.cells = self.cells.saturating_sub(amount),
            Resource::Components => self.components = self.components.saturating_sub(amount),
        }
    }
}

/// A tiny deterministic generator (LCG): the wilds need no dependency and the
/// same seed must paint the same map on every run.
struct Lcg(u64);

impl Lcg {
    fn new(seed: u64) -> Self {
        Self(
            seed.wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407),
        )
    }

    fn percent(&mut self) -> u8 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) % 100) as u8
    }
}

#[derive(Debug)]
pub struct Match {
    pub players: Vec<Player>,
    pub neutrals: Vec<NeutralStack>,
    pub piles: Vec<Pile>,
    /// M18-T1: the artefacts lying on the map.
    pub artifacts: Vec<MapArtifact>,
    /// M20-T1: the mines, each paying its owner once a day.
    pub mines: Vec<Mine>,
    /// M20-T3: the guard posts, each a wall until breached.
    pub guard_posts: Vec<GuardPost>,
    /// M20-T2: the chests still on the map, and the one waiting for a pick.
    pub chests: Vec<Chest>,
    pub pending_chest: Option<PendingChest>,
    /// M25-T1: the map's teachers.
    /// M25-T2: the map's recruiting grounds.
    pub dwellings: Vec<Dwelling>,
    pub stones: Vec<LearningStone>,
    pub arenas: Vec<Arena>,
    pub pending_arena: Option<PendingArena>,
    pub towns: Vec<Town>,
    /// Tile classes (issue #39, seeded since #64/M9-T1): a fresh match is
    /// clear everywhere until `seed_standard` roughs/blocks its arrangement.
    pub terrain: Vec<Terrain>,
    /// Per player (same order as `players`), the tiles that player has EVER
    /// seen (M13-T3): one `MAP_W * MAP_H` bitmap, x-major like `terrain`.
    /// Updated on spawn, after every walk and at the day rollover.
    pub seen: Vec<Vec<bool>>,
    current: usize,
    pub day: u32,
    pub winner: Option<u8>,
    /// M28-T1: what this match is ABOUT, and the clock it runs on. `None` keeps
    /// the old sandbox ending (elimination only).
    pub objective: Option<Objective>,
    pub day_limit: Option<u32>,
    /// M28-T1: why it ended, in the player's words.
    pub win_reason: Option<String>,
}

/// M28-T1: the goal a scenario is played against.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Objective {
    /// Take the town at `pos` from `from` — the seat that must lose it wins the
    /// match for whoever ends up holding it.
    CaptureTown { pos: Pos, from: u8 },
}

/// Level thresholds for hero XP: cumulative 50 x triangular (50, 150, 300...).
fn level_for_xp(xp: u64) -> u16 {
    let mut level = 1u64;
    while xp >= 50 * level * (level + 1) / 2 && level < 30 {
        level += 1;
    }
    level as u16
}

/// Serializable projection of a match, personalized per receiving player (`you`).
/// The transport computes countdowns from `turn_seconds`; wall time stays out of the core.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchView {
    pub match_id: String,
    pub you: u8,
    pub day: u32,
    pub current_player: u8,
    pub turn_seconds: u16,
    pub winner: Option<u8>,
    /// M28-T1: the scenario's goal, the clock, and why the match ended.
    #[serde(default)]
    pub objective: Option<String>,
    #[serde(default)]
    pub days_left: Option<u32>,
    #[serde(default)]
    pub win_reason: Option<String>,
    /// The adventure grid's dimensions (M13-T1); `terrain` and `seen` are
    /// x-major strings of `map_w * map_h` marks.
    #[serde(default = "default_map_dim")]
    pub map_w: u8,
    #[serde(default = "default_map_dim")]
    pub map_h: u8,
    /// The adventure terrain, x-major (index x * map_w + y):
    /// '.', '=' (rough), 'x' (blocked).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terrain: Option<String>,
    /// M13-T3: what THIS player has seen, one '0'/'1' mark per tile, x-major
    /// like `terrain`. Absent only in payloads written before fog existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen: Option<String>,
    pub players: Vec<PlayerView>,
    pub piles: Vec<PileView>,
    /// M18-T1: the artefacts this seat has SEEN (static things are remembered).
    #[serde(default)]
    pub artifacts: Vec<MapArtifactView>,
    pub neutrals: Vec<NeutralView>,
    pub towns: Vec<TownView>,
    /// M20-T1: the mines this seat has seen (static, so remembered like towns).
    #[serde(default)]
    pub mines: Vec<MineView>,
    /// M21-T1: the forge's menu — what this seat's town can upgrade, and the
    /// price per creature. Empty without a forge, so the client shows no button.
    #[serde(default)]
    pub upgrades: Vec<UpgradeView>,
    /// M25-T2: the dwellings this seat has seen.
    #[serde(default)]
    pub dwellings: Vec<DwellingView>,
    /// M25-T1: the map's teachers, and the arena's unanswered question.
    #[serde(default)]
    pub stones: Vec<Pos>,
    #[serde(default)]
    pub arenas: Vec<Pos>,
    #[serde(default)]
    pub arena_offer: Option<Pos>,
    /// M20-T3: the guard posts this seat has seen (static, so remembered).
    #[serde(default)]
    pub guard_posts: Vec<GuardPostView>,
    /// M20-T2: the chest this seat is being asked about. Owner-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chest_offer: Option<ChestOfferView>,
    /// M19-T4: the adventure spells THIS seat's hero knows, with their prices —
    /// the client's map HUD is built from this list, never from fixed names.
    #[serde(default)]
    pub adventure_spells: Vec<AdventureSpellView>,
}

/// M21-T1: one row of the forge's menu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpgradeView {
    pub from: String,
    pub to: String,
    pub price: u16,
    /// M22-T3: what the upgraded kind does, so the panel can say it.
    #[serde(default)]
    pub ability: Option<String>,
}

/// M20-T3: one guard post as this seat sees it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuardPostView {
    pub pos: Pos,
    pub breached: bool,
    pub army: Vec<HeroStackView>,
}

/// M20-T2: the chest question as the owning seat sees it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChestOfferView {
    pub pos: Pos,
    pub scrap: u16,
    pub xp: u64,
}

/// M20-T1: one mine as this seat sees it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MineView {
    pub pos: Pos,
    pub resource: Resource,
    pub amount: u16,
    pub owner: Option<u8>,
}

/// M19-T4: one map spell as the snapshot serves it. `tile` says whether the cast
/// aims at a map tile (far sight) or not (town portal).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdventureSpellView {
    pub name: String,
    pub school: School,
    pub cost: u16,
    pub tile: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TownView {
    pub owner: u8,
    pub pos: Pos,
    /// M24-T1: the town's line, and the kinds it can sell right now — the
    /// client pages these, it does not mirror the ladder.
    #[serde(default)]
    pub faction: String,
    #[serde(default)]
    pub recruitable: Vec<String>,
    pub buildings: Vec<String>,
    pub garrison: Vec<HeroStackView>,
    /// M11-T1: the building under construction, if any. Absent when the
    /// queue is empty so protocol-1 consumers stay byte-compatible.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queued: Option<String>,
    /// M14-T3: creatures in the town's dwelling pool. Absent when empty, so a
    /// payload written before the pool existed still parses.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub available: Vec<HeroStackView>,
}

/// M27-T1: one hero as a seat sees it. `owner` decides what is private: the
/// book, the bag, the skills and the level-up offers.
fn hero_view(h: &Hero, owner: bool) -> HeroView {
    HeroView {
        name: h.name.clone(),
        pos: h.pos,
        movement_points: h.movement_points,
        level: h.level,
        xp: h.xp,
        mana: h.mana,
        mana_max: h.mana_max(),
        attack: h.attack,
        defense: h.defense,
        power: h.power,
        knowledge: h.knowledge,
        skills: if owner { h.skills.clone() } else { vec![] },
        artifacts: if owner { h.artifacts.clone() } else { vec![] },
        spells: if owner { h.spells.clone() } else { vec![] },
        machines: h.machines.iter().map(|m| m.name().to_string()).collect(),
        pending: if owner {
            h.pending
                .iter()
                .map(|o| LevelUpOfferView {
                    level: o.level,
                    options: o.options,
                })
                .collect()
        } else {
            vec![]
        },
        army: h
            .army
            .iter()
            .map(|s| HeroStackView {
                kind: s.unit.kind.to_string(),
                count: s.count,
            })
            .collect(),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerView {
    pub id: u8,
    /// M24-T1: the seat's line.
    #[serde(default)]
    pub faction: String,
    pub alive: bool,
    /// M27-T1: the whole roster; `hero` below stays as the first of them so
    /// older readers (and the client before the strip) keep working.
    #[serde(default)]
    pub heroes: Vec<HeroView>,
    pub scrap: u16,
    pub cells: u16,
    pub components: u16,
    pub hero: Option<HeroView>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeroStackView {
    pub kind: String,
    pub count: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeroView {
    pub name: String,
    pub pos: Pos,
    pub movement_points: u16,
    pub army: Vec<HeroStackView>,
    /// M30-T3: the war machines this hero carries.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub machines: Vec<String>,
    /// Battle-won experience (1 per 10 loser pool) and the current level.
    pub level: u16,
    pub xp: u64,
    /// M12: spell points left and their cap for this knowledge.
    #[serde(default)]
    pub mana: u16,
    #[serde(default)]
    pub mana_max: u16,
    /// M17-T1: the four primary stats. Defaults keep older payloads readable.
    #[serde(default)]
    pub attack: u8,
    #[serde(default)]
    pub defense: u8,
    #[serde(default)]
    pub power: u8,
    #[serde(default)]
    pub knowledge: u8,
    /// M17-T3: learned skills and their ranks. Owner-only, like the offer.
    #[serde(default)]
    pub skills: Vec<Skill>,
    /// M18-T1: what the hero carries. Owner-only, like the skills.
    #[serde(default)]
    pub artifacts: Vec<ArtifactKind>,
    /// M19-T1: the hero's book. Owner-only, like the skills and the bag.
    #[serde(default)]
    pub spells: Vec<SpellKind>,
    /// M17-T2: levels waiting for a pick. Only the OWNING seat ever sees these.
    #[serde(default)]
    pub pending: Vec<LevelUpOfferView>,
}

/// M17-T2: one pending level-up as the owner sees it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelUpOfferView {
    pub level: u16,
    pub options: [Offer; 2],
}

/// M20-T1: a mine on the map — a static thing its owner is paid from every day.
#[derive(Debug, Clone, PartialEq)]
pub struct Mine {
    pub pos: Pos,
    pub resource: Resource,
    pub amount: u16,
    pub owner: Option<u8>,
}

/// M20-T3: a guard post — a wall until an army breaks it. Its garrison is the
/// thing you fight, and once breached the tile is plain ground for both seats.
#[derive(Debug, Clone)]
pub struct GuardPost {
    pub pos: Pos,
    pub army: Vec<HeroStack>,
    pub breached: bool,
}

/// M25-T2: a neutral dwelling on the map — beat its guards, flag it, and from
/// then on it feeds your army a week at a time without a town.
#[derive(Debug, Clone, PartialEq)]
pub struct Dwelling {
    pub pos: Pos,
    pub kind: &'static str,
    pub guards: Vec<HeroStack>,
    pub flagged: Option<u8>,
    pub stock: u16,
}

/// M25-T2: one dwelling as this seat sees it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DwellingView {
    pub pos: Pos,
    pub kind: String,
    pub stock: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<u8>,
}

/// M25-T1: a learning stone — pays once per seat, and never again.
#[derive(Debug, Clone, PartialEq)]
pub struct LearningStone {
    pub pos: Pos,
    /// The seats that already drank: one use each, like the real thing.
    pub used: Vec<u8>,
}

/// M25-T1: an arena — asks the hero which stat to sharpen, once per seat.
#[derive(Debug, Clone, PartialEq)]
pub struct Arena {
    pub pos: Pos,
    pub used: Vec<u8>,
}

/// M25-T1: the arena's unanswered question.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PendingArena {
    pub player: u8,
    pub at: Pos,
}

/// M20-T2: a chest on the map. Stepping on it STOPS the hero and asks the seat
/// to pick: the scrap or the experience.
#[derive(Debug, Clone, PartialEq)]
pub struct Chest {
    pub pos: Pos,
    pub scrap: u16,
    pub xp: u64,
}

/// M20-T2: the question a found chest is waiting on, one at a time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PendingChest {
    pub player: u8,
    pub at: Pos,
    pub scrap: u16,
    pub xp: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PileView {
    pub pos: Pos,
    pub resource: Resource,
    pub amount: u16,
}

/// M18-T1: an artefact on the map, as this seat has seen it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapArtifactView {
    pub pos: Pos,
    pub kind: ArtifactKind,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NeutralView {
    pub pos: Pos,
    pub count: u16,
    /// Map-identifiable unit kind; `#[serde(default)]` keeps old payloads valid.
    #[serde(default)]
    pub kind: String,
}

impl MatchView {
    /// Fixture for serde tests.
    pub fn test_fixture(you: u8, turn_seconds: u16, current_player: u8) -> Self {
        Self {
            match_id: "m1".into(),
            you,
            day: 1,
            current_player,
            turn_seconds,
            winner: None,
            objective: None,
            days_left: None,
            win_reason: None,
            map_w: MAP_W,
            map_h: MAP_H,
            terrain: None,
            seen: None,
            players: vec![
                PlayerView {
                    id: 1,
                    faction: Faction::Settlers.name().to_string(),
                    alive: true,
                    heroes: vec![],
                    scrap: 0,
                    cells: 0,
                    components: 0,
                    hero: None,
                },
                PlayerView {
                    id: 2,
                    faction: Faction::Settlers.name().to_string(),
                    alive: true,
                    heroes: vec![],
                    scrap: 0,
                    cells: 0,
                    components: 0,
                    hero: None,
                },
            ],
            neutrals: vec![],
            piles: vec![],
            artifacts: vec![],
            towns: vec![],
            mines: vec![],
            dwellings: vec![],
            stones: vec![],
            arenas: vec![],
            arena_offer: None,
            upgrades: vec![],
            guard_posts: vec![],
            chest_offer: None,
            adventure_spells: vec![],
        }
    }
}

/// M24-T3: the starter army of a faction — one column of its level-1 kind.
fn hero_starter(name: &str, owner: u8, pos: Pos, faction: Faction) -> Hero {
    let mut hero = Hero::new(name, owner, pos);
    let unit = match faction {
        Faction::Settlers => RIFLEMAN,
        Faction::Swarm => RAIDER,
    };
    hero.army = vec![HeroStack { unit, count: 10 }];
    hero.movement_points = hero.daily_allowance();
    hero
}

impl Match {
    /// Two-player start: "Ash" (player 1) top-left, "Bolt" (player 2) bottom-right,
    /// fresh daily movement points, no piles or neutrals. Tests place extras explicitly.
    pub fn new_two_players() -> Self {
        // M24-T3: each seat starts with its own line in the ranks.
        let mut game = Self {
            // M28-T1: a plain two-seat map has no objective and no clock.
            objective: None,
            day_limit: None,
            win_reason: None,
            players: vec![
                Player {
                    id: 1,
                    faction: Faction::Settlers,
                    scrap: 500,
                    cells: 400,
                    components: 100,
                    alive: true,
                    heroes: vec![hero_starter("Ash", 1, P1_START, Faction::Settlers)],
                },
                Player {
                    id: 2,
                    faction: Faction::Swarm,
                    scrap: 500,
                    cells: 400,
                    components: 100,
                    alive: true,
                    heroes: vec![hero_starter("Bolt", 2, P2_START, Faction::Swarm)],
                },
            ],
            neutrals: vec![],
            piles: vec![],
            artifacts: vec![],
            mines: vec![],
            chests: vec![],
            pending_chest: None,
            dwellings: vec![],
            stones: vec![],
            arenas: vec![],
            pending_arena: None,
            guard_posts: vec![],
            towns: vec![
                Town {
                    owner: 1,
                    pos: P1_START,
                    faction: Faction::Settlers,
                    garrison: vec![],
                    buildings: vec!["village_hall"],
                    build_queue: None,
                    available: vec![],
                },
                Town {
                    owner: 2,
                    pos: P2_START,
                    faction: Faction::Swarm,
                    garrison: vec![],
                    buildings: vec!["village_hall"],
                    build_queue: None,
                    available: vec![],
                },
            ],
            terrain: vec![Terrain::Clear; MAP_W as usize * MAP_H as usize],
            seen: vec![vec![false; MAP_W as usize * MAP_H as usize]; 2],
            current: 0,
            day: 1,
            winner: None,
        };
        // M13-T3: a match opens with the tiles around both spawns already seen.
        game.reveal();
        game
    }

    /// The tiles `player_id` can see RIGHT NOW: a Chebyshev radius of
    /// `HERO_SIGHT` around the hero and around every town it owns (M13-T3).
    /// M17-T3: scouting widens the HERO's ring (+1 / +2 / +3); a town sees its
    /// own five tiles whatever its owner has learned.
    pub fn vision_of(&self, player_id: u8) -> Vec<bool> {
        let mut visible = vec![false; MAP_W as usize * MAP_H as usize];
        let centres = self
            .towns
            .iter()
            .filter(|t| t.owner == player_id)
            .map(|t| (t.pos, HERO_SIGHT))
            .chain(
                self.players
                    .iter()
                    .flat_map(|p| p.heroes.iter())
                    .filter(|h| h.owner == player_id)
                    .map(|h| (h.pos, HERO_SIGHT + h.skill_rank(SkillKind::Scouting))),
            );
        for (c, reach) in centres {
            let reach = i16::from(reach);
            for dx in -reach..=reach {
                for dy in -reach..=reach {
                    let (x, y) = (i16::from(c.x) + dx, i16::from(c.y) + dy);
                    if (0..i16::from(MAP_W)).contains(&x) && (0..i16::from(MAP_H)).contains(&y) {
                        visible[tile_index(x as u8, y as u8)] = true;
                    }
                }
            }
        }
        visible
    }

    /// Folds every player's current vision into their remembered bitmap.
    pub fn reveal(&mut self) {
        let ids: Vec<u8> = self.players.iter().map(|p| p.id).collect();
        for id in ids {
            let Some(i) = self.players.iter().position(|p| p.id == id) else {
                continue;
            };
            let now = self.vision_of(id);
            let remembered = &mut self.seen[i];
            for (tile, visible) in now.iter().enumerate() {
                remembered[tile] |= *visible;
            }
        }
    }

    /// A player's remembered bitmap; all-unseen for an unknown player id.
    fn seen_by(&self, player_id: u8) -> Vec<bool> {
        self.players
            .iter()
            .position(|p| p.id == player_id)
            .map(|i| self.seen[i].clone())
            .unwrap_or_else(|| vec![false; MAP_W as usize * MAP_H as usize])
    }

    /// Places a tile class; a single class per tile (issue #39).
    pub fn place_terrain(&mut self, x: u8, y: u8, class: Terrain) -> Result<(), Reject> {
        if x >= MAP_W || y >= MAP_H {
            return Err(Reject::OutOfBounds);
        }
        self.terrain[tile_index(x, y)] = class;
        Ok(())
    }

    /// The points one step onto this tile costs, before any diagonal factor.
    /// `pathfinding` is the mover's rank: it cheapens rough ground (M17-T3) and
    /// nothing else.
    pub fn step_cost(&self, pos: Pos, pathfinding: u8) -> Option<u16> {
        if pos.x >= MAP_W || pos.y >= MAP_H {
            return None;
        }
        match self.terrain[tile_index(pos.x, pos.y)] {
            Terrain::Clear => Some(CLEAR_COST),
            Terrain::Rough => Some(rough_cost(pathfinding)),
            Terrain::Road => Some(ROAD_COST),
            Terrain::Blocked => None,
        }
    }

    /// One step's price including the 141% diagonal factor (M13-T2). The skill
    /// discount rides the BASE, so a diagonal rough step stays 141% of it.
    pub fn step_cost_between(&self, from: Pos, to: Pos, pathfinding: u8) -> Option<u16> {
        let base = self.step_cost(to, pathfinding)?;
        Some(if from.x != to.x && from.y != to.y {
            base * DIAGONAL_PCT / 100
        } else {
            base
        })
    }

    /// Whether standing on `pos` opens a battle (a neutral or an enemy hero).
    fn hosts_encounter(&self, pos: Pos) -> bool {
        self.dwellings
            .iter()
            .any(|d| d.pos == pos && !d.guards.is_empty())
            || self.guard_posts.iter().any(|p| p.pos == pos && !p.breached)
            || self.neutrals.iter().any(|n| n.pos == pos)
            || self
                .players
                .iter()
                .flat_map(|p| p.heroes.iter())
                .any(|h| h.pos == pos)
    }

    pub fn current_player(&self) -> u8 {
        self.players[self.current].id
    }

    pub fn hero(&self, name: &str) -> &Hero {
        // M27-T1: every hero on every seat, not just the seat's first.
        self.players
            .iter()
            .flat_map(|p| p.heroes.iter())
            .find(|h| h.name == name)
            .unwrap()
    }

    /// Public: tests (cucumber fixtures) and transports need to place state directly.
    pub fn hero_mut(&mut self, name: &str) -> &mut Hero {
        self.players
            .iter_mut()
            .flat_map(|p| p.heroes.iter_mut())
            .find(|h| h.name == name)
            .unwrap()
    }

    pub fn place_pile(&mut self, resource: Resource, amount: u16, pos: Pos) {
        self.piles.push(Pile {
            pos,
            resource,
            amount,
        });
    }

    /// M20-T3: a guard post holding a pass.
    pub fn place_guard_post(&mut self, army: Vec<HeroStack>, pos: Pos) {
        self.guard_posts.push(GuardPost {
            pos,
            army,
            breached: false,
        });
    }

    /// M20-T3: the battle over a post was won — the pass opens for everyone.
    pub fn breach_guard_post(&mut self, pos: Pos) -> bool {
        match self.guard_posts.iter_mut().find(|p| p.pos == pos) {
            Some(p) if !p.breached => {
                p.breached = true;
                true
            }
            _ => false,
        }
    }

    /// M20-T2: a chest — it stops the walk and asks scrap-or-experience.
    /// M25-T1: the two teachers.
    /// M25-T2: a neutral dwelling and the stack that holds it.
    pub fn place_dwelling(&mut self, pos: Pos, kind: &'static str, guards: Vec<(u16, Unit)>) {
        self.dwellings.push(Dwelling {
            pos,
            kind,
            guards: guards
                .into_iter()
                .map(|(count, unit)| HeroStack { unit, count })
                .collect(),
            flagged: None,
            stock: 0,
        });
    }

    pub fn place_stone(&mut self, pos: Pos) {
        self.stones.push(LearningStone { pos, used: vec![] });
    }

    pub fn place_arena(&mut self, pos: Pos) {
        self.arenas.push(Arena { pos, used: vec![] });
    }

    pub fn place_chest(&mut self, scrap: u16, xp: u64, pos: Pos) {
        self.chests.push(Chest { pos, scrap, xp });
    }

    /// M20-T1: a mine — unowned until a hero steps on it.
    pub fn place_mine(&mut self, resource: Resource, amount: u16, pos: Pos) {
        self.mines.push(Mine {
            pos,
            resource,
            amount,
            owner: None,
        });
    }

    pub fn place_artifact(&mut self, artifact: ArtifactKind, pos: Pos) {
        self.artifacts.push(MapArtifact { pos, artifact });
    }

    pub fn place_neutral(&mut self, unit: Unit, count: u16, pos: Pos) {
        self.neutrals.push(NeutralStack { pos, unit, count });
    }

    /// Standard deterministic encounter seeding for live matches; tests that need
    /// precise boards keep using `new_two_players()` + explicit placement.
    pub fn seed_standard(&mut self) {
        // M28-T2: every seeded match is a scenario — a goal and a month.
        self.objective = Some(Objective::CaptureTown {
            pos: P2_START,
            from: 2,
        });
        self.day_limit = Some(30);
        self.place_pile(Resource::Cells, 50, Pos { x: 5, y: 5 });
        self.place_pile(Resource::Cells, 50, Pos { x: 10, y: 10 });
        self.place_pile(Resource::Scrap, 30, Pos { x: 4, y: 10 });
        self.place_pile(Resource::Components, 20, Pos { x: 11, y: 4 });
        self.place_neutral(ARCHER, 6, Pos { x: 8, y: 8 });
        self.place_neutral(RAIDER, 4, Pos { x: 5, y: 2 });
        // M3: standard armies carry a ranged element too (composition T1).
        for p in &mut self.players {
            if let Some(h) = p.first_hero_mut() {
                h.army.push(HeroStack {
                    unit: crate::game::ARCHER,
                    count: 4,
                });
                // M18-T4: the army just changed, so the day-1 pool must be ITS
                // allowance — `Hero::new` computed one from riflemen alone.
                h.movement_points = h.daily_allowance();
            }
        }
        // M21-T3: the far half of the map carries the upgraded kinds, so the
        // wilds grow with the player. OFF the frozen bot route and its greedy
        // order (nearest target is still (10,13)).
        // M25-T1: the map's teachers, off the frozen bot route and the human
        // corridor, so no pinned walk drinks by accident.
        self.place_stone(Pos { x: 2, y: 5 });
        self.place_arena(Pos { x: 4, y: 14 });
        // M25-T2: one dwelling per faction, guarded, off the frozen bot route.
        self.place_dwelling(Pos { x: 8, y: 17 }, "riflemen", vec![(3, RAIDER)]);
        self.place_dwelling(Pos { x: 18, y: 12 }, "wolves", vec![(2, SCAVENGER)]);
        self.place_neutral(DIRE_WOLF, 2, Pos { x: 12, y: 16 });
        self.place_neutral(REVENANT, 1, Pos { x: 16, y: 8 });
        self.place_neutral(WOLF, 4, Pos { x: 10, y: 13 });
        // M18-T1: two artefacts, one inside the home sight (the wire can read it
        // from the first snapshot) and one out in the wilds. Both OFF the frozen
        // bot route (15,15)->(10,13)->(10,10)->(5,2) and the human corridor
        // (0,0)->(5,2), so no pinned walk picks one up by accident.
        self.place_artifact(ArtifactKind::SwiftBoots, Pos { x: 0, y: 3 });
        self.place_artifact(ArtifactKind::OiledBlade, Pos { x: 12, y: 1 });
        // M10-T2: the new kinds join the seeding, OFF the frozen bot route
        // and greedy targeting order (nearest target stays (10,13) at 7).
        self.place_neutral(SCAVENGER, 3, Pos { x: 2, y: 9 });
        self.place_neutral(GHOUL, 2, Pos { x: 13, y: 6 });
        // M20-T1: two mines, both OFF the frozen bot route
        // (15,15)->(10,13)->(10,10)->(5,2), the human corridor (0,0)->(5,2) and
        // every seeded neutral above.
        // M20-T3: one post walling the home region's far corner, off the frozen
        // bot route (15,15)->(10,13)->(10,10)->(5,2) and the human corridor.
        self.place_guard_post(
            vec![HeroStack {
                unit: RAIDER,
                count: 8,
            }],
            Pos { x: 6, y: 6 },
        );
        // M20-T2: one chest on the home corridor, one day's walk away.
        self.place_chest(500, 300, Pos { x: 3, y: 1 });
        self.place_mine(Resource::Scrap, 2, Pos { x: 1, y: 7 });
        self.place_mine(Resource::Cells, 100, Pos { x: 13, y: 9 });
        // M9-T1 (#64): standard matches finally use the terrain classes.
        // Deterministic placement, chosen OFF the frozen wire choreography
        // (endings-over-wire bot route (15,15)->(10,13)->(10,10)->(5,2) and
        // the human corridor (0,0)->(5,2)) so pinned routes stay pinned.
        // Static constants, in-bounds by construction: write the field
        // directly instead of place_terrain's fallible guard.
        for (x, y) in [
            (4, 8),
            (7, 13),
            (12, 2),
            (13, 3),
            (2, 6),
            (14, 10),
            (1, 12),
            (11, 7),
        ] {
            self.terrain[tile_index(x, y)] = Terrain::Rough;
        }
        for (x, y) in [(3, 3), (9, 1), (5, 11), (13, 9), (6, 7)] {
            self.terrain[tile_index(x, y)] = Terrain::Blocked;
        }
    }

    /// Fills everything outside the home region (x < 16, y < 16) with designed
    /// wilds, deterministically from `seed`: a rubble field, a highland, a
    /// scatter, and a clear corridor that keeps the far corner reachable.
    /// The home region keeps its pinned layout untouched (M13-T1).
    pub fn seed_wilds(&mut self, seed: u64) {
        const HOME: u8 = HOME_SIZE;
        let mut rng = Lcg::new(seed);
        for x in 0..MAP_W {
            for y in 0..MAP_H {
                if x < HOME && y < HOME {
                    continue;
                }
                let roll = rng.percent();
                let rubble = (20..=26).contains(&x) && (3..=11).contains(&y);
                let highland = (3..=13).contains(&x) && (20..=30).contains(&y);
                let class = if rubble && roll < 35 {
                    Terrain::Blocked
                } else if (highland && roll < 30) || roll < 12 {
                    Terrain::Rough
                } else {
                    Terrain::Clear
                };
                self.terrain[tile_index(x, y)] = class;
            }
        }
        for x in HOME..MAP_W {
            for y in HOME..HOME + 2 {
                self.terrain[tile_index(x, y)] = Terrain::Clear;
            }
        }
        for y in HOME..MAP_H {
            for x in MAP_W - 2..MAP_W {
                self.terrain[tile_index(x, y)] = Terrain::Clear;
            }
        }
    }

    pub fn apply(&mut self, intent: Intent) -> Result<Vec<Event>, Reject> {
        if self.winner.is_some() {
            return Err(Reject::GameOver);
        }
        match intent {
            Intent::Move { hero, dest } => self.apply_move(&hero, dest),
            Intent::ChooseLevelUp { pick } => self.apply_levelup(pick),
            Intent::ChooseChest { pick } => self.apply_choose_chest(pick),
            Intent::ChooseArena { pick } => self.apply_choose_arena(pick),
            Intent::RecruitAt { pos, count } => self.apply_recruit_at(pos, count),
            Intent::Trade { give, take, amount } => self.apply_trade(give, take, amount),
            Intent::BuyMachine { kind } => self.apply_buy_machine(&kind),
            Intent::HandOff {
                from,
                to,
                kind,
                count,
            } => self.apply_hand_off(&from, &to, &kind, count),
            Intent::CastAdventure { spell, target } => self.apply_cast_adventure(&spell, target),
            Intent::EndTurn => self.apply_end_turn(),
        }
    }

    /// M20-T2: answers the waiting chest. The reward lands only here, so a turn
    /// that ends with the question unanswered keeps the choice for later.
    fn apply_choose_chest(&mut self, pick: u8) -> Result<Vec<Event>, Reject> {
        let pending = self.pending_chest.ok_or(Reject::NoPendingChest)?;
        if pending.player != self.current_player() {
            return Err(Reject::NotYourTurn);
        }
        let mut events = vec![Event::ChestChosen {
            player: pending.player,
            pick,
        }];
        match pick {
            0 => {
                if let Some(p) = self.players.iter_mut().find(|p| p.id == pending.player) {
                    p.scrap = p.scrap.saturating_add(pending.scrap);
                }
            }
            1 => events.extend(self.grant_xp(pending.player, pending.xp)),
            _ => return Err(Reject::BadPick),
        }
        self.pending_chest = None;
        Ok(events)
    }

    /// M30-T3: the blacksmith sells machines to the hero standing in town.
    fn apply_buy_machine(&mut self, kind: &str) -> Result<Vec<Event>, Reject> {
        let player_id = self.current_player();
        let Some(machine) = ALL_MACHINES.iter().find(|m| m.name() == kind) else {
            return Err(Reject::UnknownUnit);
        };
        let town = self
            .towns
            .iter()
            .find(|t| t.owner == player_id)
            .ok_or(Reject::NoTown)?;
        if !town.buildings.contains(&"blacksmith") {
            return Err(Reject::NotUnlocked);
        }
        let town_pos = town.pos;
        let hero = self
            .players
            .iter()
            .find(|p| p.id == player_id)
            .and_then(|p| p.first_hero())
            .ok_or(Reject::UnknownHero)?;
        if hero.pos != town_pos {
            return Err(Reject::NotInTown);
        }
        if hero.machines.contains(machine) {
            return Err(Reject::AlreadyBuilt);
        }
        let cost = [(Resource::Scrap, machine.price())];
        let player = self.players.iter_mut().find(|p| p.id == player_id).unwrap();
        if !Self::afford(player, &cost) {
            return Err(Reject::NotEnoughResources);
        }
        Self::pay(player, &cost);
        if let Some(h) = player.first_hero_mut() {
            h.machines.push(*machine);
        }
        Ok(vec![Event::MachineBought {
            player: player_id,
            kind: machine.name().to_string(),
        }])
    }

    /// M27-T2: hero-to-hero hand-off. Both heroes belong to the acting seat and
    /// must stand together — the town's garrison transfer (M11) is the twin.
    fn apply_hand_off(
        &mut self,
        from: &str,
        to: &str,
        kind: &str,
        count: u16,
    ) -> Result<Vec<Event>, Reject> {
        let player_id = self.current_player();
        let roster = self
            .players
            .iter()
            .find(|p| p.id == player_id)
            .ok_or(Reject::UnknownHero)?;
        let giver = roster.hero(from).ok_or(Reject::UnknownHero)?;
        let taker = roster.hero(to).ok_or(Reject::UnknownHero)?;
        if giver.pos != taker.pos {
            return Err(Reject::NotTogether);
        }
        let have = giver
            .army
            .iter()
            .find(|s| s.unit.kind == kind)
            .map(|s| s.count)
            .unwrap_or(0);
        if count == 0 || count > have {
            return Err(Reject::NotAvailable);
        }
        let unit = crate::battle::unit_kind(kind);
        let player = self.players.iter_mut().find(|p| p.id == player_id).unwrap();
        if let Some(h) = player.hero_mut(from) {
            if let Some(i) = h.army.iter().position(|s| s.unit.kind == kind) {
                h.army[i].count -= count;
                if h.army[i].count == 0 {
                    h.army.remove(i);
                }
            }
        }
        let Some(h) = player.hero_mut(to) else {
            return Err(Reject::UnknownHero);
        };
        match h.army.iter_mut().find(|s| s.unit.kind == kind) {
            Some(stack) => stack.count += count,
            None => {
                if h.army.len() >= 7 {
                    return Err(Reject::ArmyFull);
                }
                h.army.push(HeroStack { unit, count });
            }
        }
        Ok(vec![Event::HandedOff {
            player: player_id,
            from: from.to_string(),
            to: to.to_string(),
            kind: kind.to_string(),
            count,
        }])
    }

    /// M26-T1: the market — two of one resource buy one of another. The rate is
    /// a constant, not a per-town number, so a replay prices it the same way.
    fn apply_trade(
        &mut self,
        give: Resource,
        take: Resource,
        amount: u16,
    ) -> Result<Vec<Event>, Reject> {
        let player_id = self.current_player();
        if give == take {
            return Err(Reject::SameResource);
        }
        let town = self
            .towns
            .iter()
            .find(|t| t.owner == player_id)
            .ok_or(Reject::NotInTown)?;
        if !town.buildings.contains(&"marketplace") {
            return Err(Reject::NotUnlocked);
        }
        let Some(cost) = amount.checked_mul(TRADE_RATE) else {
            return Err(Reject::NotEnoughResources);
        };
        let player = self.players.iter().find(|p| p.id == player_id).unwrap();
        if player.stock(give) < cost {
            return Err(Reject::NotEnoughResources);
        }
        let p = self.players.iter_mut().find(|p| p.id == player_id).unwrap();
        Self::pay(p, &[(give, cost)]);
        match take {
            Resource::Scrap => p.scrap = p.scrap.saturating_add(amount),
            Resource::Cells => p.cells = p.cells.saturating_add(amount),
            Resource::Components => p.components = p.components.saturating_add(amount),
        }
        Ok(vec![Event::Traded {
            player: player_id,
            give,
            take,
            amount,
        }])
    }

    /// M25-T2: buy creatures where they live. The hero must stand on a dwelling
    /// this seat owns; the price and the rules come from `unit_tier`.
    fn apply_recruit_at(&mut self, pos: Pos, count: u16) -> Result<Vec<Event>, Reject> {
        let player = self.current_player();
        let hero = self
            .players
            .iter()
            .find(|p| p.id == player)
            .and_then(|p| p.first_hero())
            .ok_or(Reject::UnknownHero)?;
        if hero.pos != pos {
            return Err(Reject::NotAtDwelling);
        }
        let i = self
            .dwellings
            .iter()
            .position(|d| d.pos == pos)
            .ok_or(Reject::NotAtDwelling)?;
        if self.dwellings[i].flagged != Some(player) {
            return Err(Reject::NotFlagged);
        }
        let kind = self.dwellings[i].kind;
        let tier = unit_tier(kind).ok_or(Reject::UnknownUnit)?;
        if count == 0 || count > self.dwellings[i].stock {
            return Err(Reject::NotAvailable);
        }
        let total = tier.price.saturating_mul(count);
        if !Self::afford(
            self.players.iter().find(|p| p.id == player).unwrap(),
            &[(Resource::Cells, total)],
        ) {
            return Err(Reject::NotEnoughResources);
        }
        let p = self.players.iter_mut().find(|p| p.id == player).unwrap();
        Self::pay(p, &[(Resource::Cells, total)]);
        let hero = p.first_hero_mut().ok_or(Reject::UnknownHero)?;
        let unit = crate::battle::unit_kind(kind);
        match hero.army.iter_mut().find(|s| s.unit.kind == kind) {
            Some(stack) => stack.count += count,
            None => {
                if hero.army.len() >= 7 {
                    return Err(Reject::ArmyFull);
                }
                hero.army.push(HeroStack { unit, count });
            }
        }
        self.dwellings[i].stock -= count;
        Ok(vec![Event::DwellingRecruited {
            player,
            pos,
            kind: kind.to_string(),
            count,
        }])
    }

    /// M25-T2: the guards fell — flag the dwelling and stock it a week.
    pub fn flag_dwelling(&mut self, pos: Pos, player: u8) -> Vec<Event> {
        let Some(i) = self.dwellings.iter().position(|d| d.pos == pos) else {
            return vec![];
        };
        let kind = self.dwellings[i].kind;
        let growth = unit_tier(kind).map(|t| t.growth).unwrap_or(0);
        let d = &mut self.dwellings[i];
        d.flagged = Some(player);
        d.guards.clear();
        d.stock = d.stock.saturating_add(growth);
        vec![Event::DwellingTaken {
            player,
            pos,
            kind: kind.to_string(),
        }]
    }

    /// M25-T2: a new week feeds every flagged dwelling.
    pub fn refill_dwellings(&mut self, events: &mut Vec<Event>) {
        for d in self.dwellings.iter_mut() {
            let Some(owner) = d.flagged else { continue };
            let growth = unit_tier(d.kind).map(|t| t.growth).unwrap_or(0);
            d.stock = d.stock.saturating_add(growth);
            events.push(Event::Growth {
                player: owner,
                kind: d.kind.to_string(),
                count: growth,
            });
        }
    }

    /// M25-T1: the arena's answer — +2 to the chosen stat, once per seat.
    fn apply_choose_arena(&mut self, pick: u8) -> Result<Vec<Event>, Reject> {
        let pending = self.pending_arena.ok_or(Reject::NoPendingArena)?;
        if pending.player != self.current_player() {
            return Err(Reject::NotYourTurn);
        }
        if pick > 1 {
            return Err(Reject::BadPick);
        }
        if let Some(a) = self.arenas.iter_mut().find(|a| a.pos == pending.at) {
            a.used.push(pending.player);
        }
        let hero = self
            .players
            .iter_mut()
            .find(|p| p.id == pending.player)
            .and_then(|p| p.first_hero_mut())
            .ok_or(Reject::NoPendingArena)?;
        if pick == 0 {
            hero.attack += 2;
        } else {
            hero.defense += 2;
        }
        self.pending_arena = None;
        Ok(vec![Event::ArenaChosen {
            player: pending.player,
            pick,
        }])
    }

    /// M19-T4: one adventure cast. The core charges the mana — the transport
    /// never does — and every price, school and rule come from `spell_spec`.
    fn apply_cast_adventure(
        &mut self,
        spell: &str,
        target: Option<Pos>,
    ) -> Result<Vec<Event>, Reject> {
        let kind = spell_by_name(spell).ok_or(Reject::UnknownSpell)?;
        let spec = spell_spec(kind);
        let SpellEffect::Adventure { tile } = spec.effect else {
            return Err(Reject::UnknownSpell);
        };
        if tile && target.is_none() {
            return Err(Reject::OutOfBounds);
        }
        if let Some(t) = target {
            if t.x >= MAP_W || t.y >= MAP_H {
                return Err(Reject::OutOfBounds);
            }
        }
        let id = self.current_player();
        let idx = self
            .players
            .iter()
            .position(|p| p.id == id)
            .ok_or(Reject::UnknownHero)?;
        let hero = self.players[idx].first_hero().ok_or(Reject::UnknownHero)?;
        if !hero.knows(kind) {
            return Err(Reject::UnknownSpell);
        }
        if hero.mana < spec.cost {
            return Err(Reject::NotEnoughMana);
        }
        let town = self.towns.iter().find(|t| t.owner == id).map(|t| t.pos);
        let mut events = vec![];
        match kind {
            // Town portal: the hero goes home, the only teleport we have.
            SpellKind::TownPortal => {
                let home = town.ok_or(Reject::NoTown)?;
                let hero = self.players[idx].first_hero_mut().unwrap();
                hero.mana -= spec.cost;
                hero.pos = home;
                let name = hero.name.clone();
                events.push(Event::HeroMoved {
                    hero: name,
                    walked: vec![home],
                    mp_left: hero.movement_points,
                });
            }
            // Far sight: a disc of the map stays remembered, for good.
            SpellKind::FarSight => {
                let at = target.expect("tile spells demand a target above");
                let hero = self.players[idx].first_hero_mut().unwrap();
                hero.mana -= spec.cost;
                self.seen[idx][tile_index(at.x, at.y)] = true;
                const FAR_SIGHT_RADIUS: i16 = 4;
                for dy in -FAR_SIGHT_RADIUS..=FAR_SIGHT_RADIUS {
                    for dx in -FAR_SIGHT_RADIUS..=FAR_SIGHT_RADIUS {
                        if dx * dx + dy * dy > FAR_SIGHT_RADIUS * FAR_SIGHT_RADIUS {
                            continue;
                        }
                        let (x, y) = (at.x as i16 + dx, at.y as i16 + dy);
                        if x < 0 || y < 0 || x >= MAP_W as i16 || y >= MAP_H as i16 {
                            continue;
                        }
                        self.seen[idx][tile_index(x as u8, y as u8)] = true;
                    }
                }
            }
            _ => return Err(Reject::UnknownSpell),
        }
        events.push(Event::AdventureCast {
            player: id,
            spell: kind,
            at: target,
        });
        Ok(events)
    }

    /// M17-T2: grants the picked stat of the current player's oldest offer.
    fn apply_levelup(&mut self, pick: u8) -> Result<Vec<Event>, Reject> {
        let id = self.current_player();
        let player = self
            .players
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or(Reject::UnknownHero)?;
        let hero = player.first_hero_mut().ok_or(Reject::UnknownHero)?;
        let offer = *hero.pending.first().ok_or(Reject::NoPendingLevelUp)?;
        let picked = *offer
            .options
            .get(usize::from(pick))
            .ok_or(Reject::BadPick)?;
        hero.pending.remove(0);
        hero.grant(picked);
        Ok(vec![Event::LevelUpChosen {
            hero: hero.name.clone(),
            offer: picked,
        }])
    }

    /// Serializable snapshot of the match for the player identified by `you`.
    /// M13-T3: it carries only what `you` has seen (static things) or can see
    /// right now (moving stacks), so nothing hidden leaks out of the payload.
    pub fn view_for(&self, match_id: &str, turn_seconds: u16, you: u8) -> MatchView {
        let remembered = self.seen_by(you);
        let visible = self.vision_of(you);
        let at = |p: Pos| tile_index(p.x, p.y);
        MatchView {
            match_id: match_id.to_string(),
            you,
            day: self.day,
            current_player: self.current_player(),
            turn_seconds,
            winner: self.winner,
            objective: self.objective_text(),
            days_left: self.day_limit.map(|l| l.saturating_sub(self.day)),
            win_reason: self.win_reason.clone(),
            map_w: MAP_W,
            map_h: MAP_H,
            // The tile CLASSES ride the whole grid: the client needs them to
            // price a route into the fog, and its advisory is the only consumer
            // that would lie if they were masked (the fog layer paints unseen
            // tiles black anyway, and a per-snapshot terrain redraw would break
            // the in-place reconcile pattern entities rely on).
            terrain: Some(
                self.terrain
                    .iter()
                    .map(|t| match t {
                        Terrain::Clear => '.',
                        Terrain::Rough => '=',
                        Terrain::Road => 'r',
                        Terrain::Blocked => 'x',
                    })
                    .collect(),
            ),
            seen: Some(
                remembered
                    .iter()
                    .map(|s| if *s { '1' } else { '0' })
                    .collect(),
            ),
            players: self
                .players
                .iter()
                .map(|p| PlayerView {
                    id: p.id,
                    faction: p.faction.name().to_string(),
                    alive: p.alive,
                    scrap: p.scrap,
                    cells: p.cells,
                    components: p.components,
                    // M27-T1: the roster, each hero by the same fog rule.
                    heroes: p
                        .heroes
                        .iter()
                        .filter(|h| p.id == you || visible[at(h.pos)])
                        .map(|h| hero_view(h, p.id == you))
                        .collect(),
                    // Your own hero always; an enemy hero only while in sight.
                    hero: p
                        .first_hero()
                        .filter(|h| p.id == you || visible[at(h.pos)])
                        .map(|h| hero_view(h, p.id == you)),
                })
                .collect(),
            // Static things are remembered once seen; moving stacks only while
            // they stand in sight (M13-T3).
            piles: self
                .piles
                .iter()
                .filter(|p| remembered[at(p.pos)])
                .map(|p| PileView {
                    pos: p.pos,
                    resource: p.resource,
                    amount: p.amount,
                })
                .collect(),
            artifacts: self
                .artifacts
                .iter()
                .filter(|a| remembered[at(a.pos)])
                .map(|a| MapArtifactView {
                    pos: a.pos,
                    kind: a.artifact,
                })
                .collect(),
            neutrals: self
                .neutrals
                .iter()
                .filter(|n| visible[at(n.pos)])
                .map(|n| NeutralView {
                    pos: n.pos,
                    count: n.count,
                    kind: n.unit.kind.to_string(),
                })
                .collect(),
            towns: self
                .towns
                .iter()
                .filter(|t| remembered[at(t.pos)])
                .map(|t| TownView {
                    owner: t.owner,
                    pos: t.pos,
                    faction: t.faction.name().to_string(),
                    // M24-T1: what this town sells RIGHT NOW — the faction's
                    // kinds whose dwelling stands. The client pages this.
                    recruitable: self.sellable_kinds(t.faction, t),
                    buildings: t.buildings.iter().map(|b| b.to_string()).collect(),
                    garrison: t
                        .garrison
                        .iter()
                        .map(|s| HeroStackView {
                            kind: s.unit.kind.to_string(),
                            count: s.count,
                        })
                        .collect(),
                    queued: t.build_queue.map(|b| b.to_string()),
                    available: t
                        .available
                        .iter()
                        .map(|s| HeroStackView {
                            kind: s.unit.kind.to_string(),
                            count: s.count,
                        })
                        .collect(),
                })
                .collect(),
            upgrades: {
                let forge = self
                    .towns
                    .iter()
                    .find(|t| t.owner == you && t.buildings.contains(&"forge"));
                match forge {
                    None => vec![],
                    // M24-T3: a town's forge only turns its own line.
                    Some(t) => [
                        "riflemen",
                        "archers",
                        "raiders",
                        "scavengers",
                        "wolves",
                        "ghouls",
                    ]
                    .iter()
                    .filter(|kind| faction_of_kind(kind) == Some(t.faction))
                    .filter_map(|kind| {
                        let to = unit_upgrade(kind)?;
                        Some(UpgradeView {
                            from: kind.to_string(),
                            to: to.kind.to_string(),
                            price: upgrade_price(kind)?,
                            ability: unit_ability(to.kind).map(|a| ability_name(a).to_string()),
                        })
                    })
                    .collect(),
                }
            },
            dwellings: self
                .dwellings
                .iter()
                .filter(|d| remembered[at(d.pos)])
                .map(|d| DwellingView {
                    pos: d.pos,
                    kind: d.kind.to_string(),
                    stock: d.stock,
                    owner: d.flagged,
                })
                .collect(),
            stones: self
                .stones
                .iter()
                .filter(|s| !s.used.contains(&you) && remembered[at(s.pos)])
                .map(|s| s.pos)
                .collect(),
            arenas: self
                .arenas
                .iter()
                .filter(|a| !a.used.contains(&you) && remembered[at(a.pos)])
                .map(|a| a.pos)
                .collect(),
            arena_offer: self.pending_arena.filter(|p| p.player == you).map(|p| p.at),
            guard_posts: self
                .guard_posts
                .iter()
                .filter(|p| remembered[at(p.pos)])
                .map(|p| GuardPostView {
                    pos: p.pos,
                    breached: p.breached,
                    army: p
                        .army
                        .iter()
                        .map(|s| HeroStackView {
                            kind: s.unit.kind.to_string(),
                            count: s.count,
                        })
                        .collect(),
                })
                .collect(),
            chest_offer: self
                .pending_chest
                .filter(|c| c.player == you)
                .map(|c| ChestOfferView {
                    pos: c.at,
                    scrap: c.scrap,
                    xp: c.xp,
                }),
            mines: self
                .mines
                .iter()
                .filter(|m| remembered[at(m.pos)])
                .map(|m| MineView {
                    pos: m.pos,
                    resource: m.resource,
                    amount: m.amount,
                    owner: m.owner,
                })
                .collect(),
            // M19-T4: the owner's map spells, priced — the wire is the client's
            // only source, and another seat's hero has no book to serve.
            adventure_spells: self
                .players
                .iter()
                .find(|p| p.id == you)
                .and_then(|p| p.first_hero())
                .map(|h| {
                    h.spells
                        .iter()
                        .filter_map(|k| {
                            let spec = spell_spec(*k);
                            match spec.effect {
                                SpellEffect::Adventure { tile } => Some(AdventureSpellView {
                                    name: spec.name.to_string(),
                                    school: spec.school,
                                    cost: spec.cost,
                                    tile,
                                }),
                                _ => None,
                            }
                        })
                        .collect()
                })
                .unwrap_or_default(),
        }
    }

    fn apply_move(&mut self, name: &str, dest: Pos) -> Result<Vec<Event>, Reject> {
        let walked = self.walk(name, dest);
        // M13-T3: the tiles walked become seen, whether or not a battle opened.
        self.reveal();
        walked
    }

    fn walk(&mut self, name: &str, dest: Pos) -> Result<Vec<Event>, Reject> {
        if dest.x >= MAP_W || dest.y >= MAP_H {
            return Err(Reject::NoPath);
        }
        let (owner, from, mp, pathfinding) = {
            let h = self
                .players
                .iter()
                .flat_map(|p| p.heroes.iter())
                .find(|h| h.name == name);
            let h = h.ok_or(Reject::UnknownHero)?;
            if h.owner != self.current_player() {
                return Err(Reject::NotYourTurn);
            }
            (
                h.owner,
                h.pos,
                h.movement_points,
                h.skill_rank(SkillKind::Pathfinding),
            )
        };
        let mut blocked = vec![];
        for p in &self.players {
            if let Some(h) = p.first_hero() {
                if h.name != name {
                    blocked.push(h.pos);
                }
            }
        }
        // M3: the enemy town was unreachable until M15-T1 — now it is a siege
        // (see the town branch in the step loop). It stays off every route as an
        // INTERMEDIATE stop (shortest_path exempts the destination tile), so a
        // path through one fails as NoPath.
        for t in &self.towns {
            if t.owner != owner && t.pos != from {
                blocked.push(t.pos);
            }
        }
        // M20-T3: an unbreached post is a wall — before `shortest_path`, so a
        // route THROUGH it fails as NoPath instead of walking through.
        for p in &self.guard_posts {
            if !p.breached && p.pos != dest {
                blocked.push(p.pos);
            }
        }
        let (path_cost, path) =
            shortest_path(from, dest, &blocked, &|p| self.step_cost(p, pathfinding))
                .ok_or(Reject::NoPath)?;
        // An arrival that opens a battle only pays for the APPROACH: the
        // encounter tile's own cost is charged when the walk stops there
        // (and the win keeps it, issue #39 review).
        let gate = match path.last().copied() {
            Some(last) if self.hosts_encounter(last) => {
                let approach = if path.len() > 1 {
                    path[path.len() - 2]
                } else {
                    from
                };
                let last_cost = self
                    .step_cost_between(approach, last, pathfinding)
                    .unwrap_or(0);
                path_cost as u64 - u64::from(last_cost)
            }
            _ => path_cost as u64,
        };
        if gate > u64::from(mp) {
            return Err(Reject::NotEnoughMovement);
        }

        let mut events = vec![];
        let mut steps: Vec<Pos> = vec![];
        let mut spent: u32 = 0;
        let mut cur = from;
        for to in path {
            let to_cost = u32::from(
                self.step_cost_between(cur, to, pathfinding)
                    .expect("routed tiles are walkable"),
            );
            // M15-T1: a foreign town is a siege, not a wall. The walk stops on
            // its tile and the transport builds the battle from the garrison —
            // but an undefended town falls here and now, no battle at all.
            let foreign_town = self.towns.iter().find(|t| t.pos == to && t.owner != owner);
            if let Some(town) = foreign_town {
                if town.garrison.is_empty() {
                    spent += to_cost;
                    self.hero_mut(name).pos = to;
                    steps.push(to);
                    let mp_left = mp - spent as u16;
                    self.hero_mut(name).movement_points = mp_left;
                    events.push(Event::HeroMoved {
                        hero: name.to_string(),
                        walked: steps,
                        mp_left,
                    });
                    events.extend(self.capture_town(to, owner));
                    return Ok(events);
                }
                self.hero_mut(name).movement_points = mp - spent as u16;
                events.push(Event::EncounterPending {
                    pos: to,
                    kind: EncounterKind::EnemyTown,
                });
                return Ok(events);
            }
            // M20-T3: an unbreached post is the encounter the walk stops on.
            if self.guard_posts.iter().any(|p| p.pos == to && !p.breached) {
                self.hero_mut(name).movement_points = mp - spent as u16;
                events.push(Event::EncounterPending {
                    pos: to,
                    kind: EncounterKind::GuardPost,
                });
                return Ok(events);
            }
            // M2: reaching a defender stops the walk and opens a tactical battle
            // (the transport builds it). The steps walked until the defender count:
            // they are deducted from the hero's movement points now.
            if self.neutrals.iter().any(|n| n.pos == to) {
                self.hero_mut(name).movement_points = mp - spent as u16;
                events.push(Event::EncounterPending {
                    pos: to,
                    kind: EncounterKind::NeutralStack,
                });
                return Ok(events);
            }
            let defender = self
                .players
                .iter()
                .flat_map(|p| p.heroes.iter())
                .find(|h| h.pos == to)
                .map(|h| h.owner);
            if defender.is_some() && defender != Some(owner) {
                self.hero_mut(name).movement_points = mp - spent as u16;
                events.push(Event::EncounterPending {
                    pos: to,
                    kind: EncounterKind::EnemyHero,
                });
                return Ok(events);
            }
            // M25-T2: a dwelling still holding its guards STOPS the walk and
            // opens the fight; a taken one is ground you may walk over.
            if let Some(i) = self.dwellings.iter().position(|d| d.pos == to) {
                let held = !self.dwellings[i].guards.is_empty()
                    && self.dwellings[i].flagged != Some(owner);
                if held {
                    spent += to_cost;
                    self.hero_mut(name).pos = to;
                    steps.push(to);
                    let mp_left = mp - spent as u16;
                    self.hero_mut(name).movement_points = mp_left;
                    events.push(Event::HeroMoved {
                        hero: name.to_string(),
                        walked: steps,
                        mp_left,
                    });
                    events.push(Event::EncounterPending {
                        pos: to,
                        kind: EncounterKind::Dwelling,
                    });
                    return Ok(events);
                }
            }
            // M25-T1: a stone pays where it lies, once per seat, and the walk
            // carries on — a teacher is not a question.
            if let Some(i) = self.stones.iter().position(|s| s.pos == to) {
                if !self.stones[i].used.contains(&owner) {
                    self.stones[i].used.push(owner);
                    events.extend(self.grant_xp(owner, 1000));
                    events.push(Event::StoneLearned {
                        player: owner,
                        pos: to,
                    });
                }
            }
            // M25-T1: an arena STOPS the walk and asks which stat to sharpen.
            if let Some(i) = self.arenas.iter().position(|a| a.pos == to) {
                if !self.arenas[i].used.contains(&owner) {
                    spent += to_cost;
                    self.hero_mut(name).pos = to;
                    steps.push(to);
                    let mp_left = mp - spent as u16;
                    self.hero_mut(name).movement_points = mp_left;
                    self.pending_arena = Some(PendingArena {
                        player: owner,
                        at: to,
                    });
                    events.push(Event::HeroMoved {
                        hero: name.to_string(),
                        walked: steps,
                        mp_left,
                    });
                    events.push(Event::ArenaFound {
                        player: owner,
                        pos: to,
                    });
                    return Ok(events);
                }
            }
            // M20-T2: a chest STOPS the walk where it lies and asks the seat a
            // question; the reward is granted on the pick, never here.
            if let Some(i) = self.chests.iter().position(|c| c.pos == to) {
                let chest = self.chests.remove(i);
                spent += to_cost;
                self.hero_mut(name).pos = to;
                steps.push(to);
                let mp_left = mp - spent as u16;
                self.hero_mut(name).movement_points = mp_left;
                self.pending_chest = Some(PendingChest {
                    player: owner,
                    at: to,
                    scrap: chest.scrap,
                    xp: chest.xp,
                });
                events.push(Event::HeroMoved {
                    hero: name.to_string(),
                    walked: steps,
                    mp_left,
                });
                events.push(Event::ChestFound {
                    player: owner,
                    pos: to,
                    scrap: chest.scrap,
                    xp: chest.xp,
                });
                return Ok(events);
            }
            if let Some(i) = self.piles.iter().position(|pl| pl.pos == to) {
                // Walking over a pile picks it up and keeps the hero moving the full path.
                let pile = self.piles.remove(i);
                let p = self.players.iter_mut().find(|p| p.id == owner).unwrap();
                match pile.resource {
                    Resource::Scrap => p.scrap = p.scrap.saturating_add(pile.amount),
                    Resource::Cells => p.cells = p.cells.saturating_add(pile.amount),
                    Resource::Components => p.components = p.components.saturating_add(pile.amount),
                }
                events.push(Event::PickedUp {
                    owner,
                    resource: pile.resource,
                    amount: pile.amount,
                    at: pile.pos,
                });
            }
            // M18-T1: an artefact is taken like a pile — same "keep walking"
            // contract — and stays on the map when the bag is full.
            if let Some(i) = self.artifacts.iter().position(|a| a.pos == to) {
                let found = self.artifacts[i].artifact;
                let took = self.hero_mut(name).take(found);
                if took {
                    self.artifacts.remove(i);
                    events.push(Event::ArtifactFound {
                        owner,
                        artifact: found,
                        at: to,
                    });
                }
            }
            spent += to_cost;
            cur = to;
            self.hero_mut(name).pos = to;
            // M20-T1: a mine changes hands with the step that lands on it. A guard
            // standing there stopped the walk above, so the capture only happens on
            // a later, unguarded visit.
            if let Some(m) = self
                .mines
                .iter()
                .position(|m| m.pos == to && m.owner != Some(owner))
            {
                self.mines[m].owner = Some(owner);
                events.push(Event::MineCaptured {
                    pos: to,
                    player: owner,
                    resource: self.mines[m].resource,
                    amount: self.mines[m].amount,
                });
            }
            // M3: stepping onto the OWN town collects the garrison into the army;
            // M19-T3: and the mage guild teaches whatever its level covers.
            if let Some(i) = self
                .towns
                .iter()
                .position(|t| t.owner == owner && t.pos == to)
            {
                let collected = std::mem::take(&mut self.towns[i].garrison);
                for stack in collected {
                    self.add_units(owner, stack.unit, stack.count);
                }
                events.extend(self.learn_from_guild(owner));
            }
            steps.push(to);
        }
        let h = self.hero_mut(name);
        h.movement_points = mp - spent as u16;
        let mp_left = h.movement_points;
        events.push(Event::HeroMoved {
            hero: name.to_string(),
            walked: steps,
            mp_left,
        });
        Ok(events)
    }

    /// M19-T3: what the owner's mage guild can teach this hero RIGHT NOW — every
    /// spell at or below the guild's level it does not already know. Deterministic
    /// on purpose: one faction, one book, and a scenario can say exactly what a
    /// guild of each level hands over.
    pub fn learn_from_guild(&mut self, player_id: u8) -> Vec<Event> {
        let Some(level) = self
            .towns
            .iter()
            .find(|t| t.owner == player_id)
            .map(guild_level)
        else {
            return vec![];
        };
        if level == 0 {
            return vec![];
        }
        let Some(hero) = self
            .players
            .iter_mut()
            .find(|p| p.id == player_id)
            .and_then(|p| p.first_hero_mut())
        else {
            return vec![];
        };
        let mut events = vec![];
        for kind in ALL_SPELLS {
            if spell_spec(kind).level <= level && !hero.knows(kind) {
                hero.learn_spell(kind);
                events.push(Event::SpellLearned {
                    player: player_id,
                    spell: kind,
                });
            }
        }
        events
    }

    /// Turn order skips eliminated players; when the turn wraps around to the
    /// first alive player (a full cycle), a new day starts and movement resets.
    fn apply_end_turn(&mut self) -> Result<Vec<Event>, Reject> {
        let old = self.current;
        let n = self.players.len();
        let mut idx = old;
        let mut wrapped = false;
        for i in 1..=n {
            let cand = (old + i) % n;
            if !self.players[cand].alive {
                continue;
            }
            // Full cycle back (including a lone survivor looping to itself) is a new day.
            wrapped = cand <= old;
            idx = cand;
            break;
        }
        let mut events = vec![];
        // M17-T2: a level-up still unanswered when the player ends its turn
        // resolves with its first option - the game never blocks on a decision.
        if let Some(h) = self
            .players
            .get_mut(old)
            .and_then(|p| p.first_hero_mut())
            .filter(|h| !h.pending.is_empty())
        {
            while !h.pending.is_empty() {
                let offer = h.pending.remove(0);
                h.grant(offer.options[0]);
                events.push(Event::LevelUpChosen {
                    hero: h.name.clone(),
                    offer: offer.options[0],
                });
            }
        }
        if wrapped {
            self.day += 1;
            // M28-T1: the scenario's clock ticks with the day.
            events.extend(self.check_clock());
            // M27-T1: every hero on every seat wakes up, not just the first.
            for p in &mut self.players {
                for h in p.heroes.iter_mut() {
                    h.movement_points = h.daily_allowance();
                    h.mana = h.daily_mana(); // M17-T1 cap + M17-T3 mysticism
                }
            }
            // M3: town income lands with the day cycle (issue #18); M20-T1 adds
            // one credit per seat for the mines it owns.
            for t in &self.towns {
                let income = town_income(t);
                if income > 0 {
                    let p = self.players.iter_mut().find(|p| p.id == t.owner).unwrap();
                    p.cells = p.cells.saturating_add(income);
                    events.push(Event::Income {
                        player: t.owner,
                        cells: income,
                        scrap: 0,
                        components: 0,
                    });
                }
            }
            let ids: Vec<u8> = self.players.iter().map(|p| p.id).collect();
            for id in ids {
                let cells = mine_income(&self.mines, id, Resource::Cells);
                let scrap = mine_income(&self.mines, id, Resource::Scrap);
                let components = mine_income(&self.mines, id, Resource::Components);
                if cells == 0 && scrap == 0 && components == 0 {
                    continue;
                }
                if let Some(p) = self.players.iter_mut().find(|p| p.id == id) {
                    p.cells = p.cells.saturating_add(cells);
                    p.scrap = p.scrap.saturating_add(scrap);
                    p.components = p.components.saturating_add(components);
                }
                events.push(Event::Income {
                    player: id,
                    cells,
                    scrap,
                    components,
                });
            }
            // M14-T3: the first day of every week beyond the first refills every
            // built dwelling — HoMM3 towns accumulate what you do not buy.
            if self.day > 1 && self.day % 7 == 1 {
                for t in self.towns.iter_mut() {
                    for building in t.buildings.clone() {
                        stock_dwelling(t, building, &mut events);
                    }
                }
                // M28-T1: the clock ticks with the day.
                // M25-T2: the map's dwellings fill on the same beat.
                self.refill_dwellings(&mut events);
            }
            // M11-T1: the queued building completes with the new day, so the
            // client sees it only after a full player cycle (HoMM3 cadence).
            // A dwelling starts stocked: an empty barracks would be dead stock
            // until the next week.
            for t in self.towns.iter_mut() {
                if let Some(queued) = t.build_queue.take() {
                    t.buildings.push(queued);
                    events.push(Event::BuildingBuilt {
                        player: t.owner,
                        building: queued.to_string(),
                    });
                    stock_dwelling(t, queued, &mut events);
                }
            }
            events.push(Event::MovementReset);
            // M19-T3: a hero that ends the day inside its own town studies its
            // mage guild — the same teacher the walk-in gives, on the day cycle.
            let in_town: Vec<u8> = self
                .players
                .iter()
                .filter_map(|p| {
                    let h = p.first_hero()?;
                    self.towns
                        .iter()
                        .any(|t| t.owner == p.id && t.pos == h.pos)
                        .then_some(p.id)
                })
                .collect();
            for id in in_town {
                events.extend(self.learn_from_guild(id));
            }
        }
        self.current = idx;
        // M13-T3: a new day re-reveals around every hero and town.
        self.reveal();
        events.push(Event::TurnStarted {
            player: self.players[idx].id,
        });
        Ok(events)
    }

    /// Battle aftermath — the transport calls these when a tactical battle ends.
    pub fn finish_move(&mut self, hero: &str, pos: Pos) {
        self.hero_mut(hero).pos = pos;
        // The aftermath can land the hero on the encounter tile (M13-T3).
        self.reveal();
    }

    /// Stores a player's army from a battle aftermath (survivors per kind).
    /// The 7-slot cap holds: survivors come from ≤ 7 battle stacks already.
    pub fn set_army(&mut self, player_id: u8, army: Vec<HeroStack>) {
        if let Some(p) = self.players.iter_mut().find(|p| p.id == player_id) {
            if let Some(h) = p.first_hero_mut() {
                h.army = army;
            }
        }
    }

    /// M12: writes the spell points a battle left the hero with (spent mana is
    /// spent whether the battle was won or lost).
    pub fn set_mana(&mut self, player_id: u8, mana: u16) {
        if let Some(p) = self.players.iter_mut().find(|p| p.id == player_id) {
            if let Some(h) = p.first_hero_mut() {
                h.mana = mana.min(h.mana_max());
            }
        }
    }

    /// Adds units to a hero's army, merging by kind (one stack per kind, cap 7).
    pub fn add_units(&mut self, player_id: u8, unit: Unit, count: u16) {
        if let Some(p) = self.players.iter_mut().find(|p| p.id == player_id) {
            if let Some(h) = p.first_hero_mut() {
                if let Some(e) = h.army.iter_mut().find(|e| e.unit.kind == unit.kind) {
                    e.count += count;
                } else if h.army.len() < 7 {
                    h.army.push(HeroStack { unit, count });
                }
            }
        }
    }

    pub fn remove_neutral_at(&mut self, pos: Pos) {
        self.neutrals.retain(|n| n.pos != pos);
    }

    /// M3 town catalog: (name → cost + prerequisite). Village Hall comes built-in.
    fn building_spec(name: &str) -> Option<(BuildingCost, Option<&'static str>)> {
        match name {
            "town_hall" => Some((vec![(Resource::Scrap, 500), (Resource::Cells, 300)], None)),
            // M14-T1: the fourth tier HoMM3 has between town hall and capital.
            "city_hall" => Some((
                vec![
                    (Resource::Scrap, 800),
                    (Resource::Cells, 500),
                    (Resource::Components, 200),
                ],
                Some("town_hall"),
            )),
            "capital" => Some((
                vec![
                    (Resource::Scrap, 1000),
                    (Resource::Cells, 800),
                    (Resource::Components, 300),
                ],
                Some("city_hall"),
            )),
            "barracks" => Some((vec![(Resource::Scrap, 400), (Resource::Cells, 200)], None)),
            "archery_range" => Some((
                vec![
                    (Resource::Scrap, 600),
                    (Resource::Cells, 300),
                    (Resource::Components, 100),
                ],
                Some("barracks"),
            )),
            // M15-T2: the fortification chain — HoMM3's walls, growth
            // multipliers and the garrison's defence bonus.
            "fort" => Some((vec![(Resource::Scrap, 600), (Resource::Cells, 400)], None)),
            "citadel" => Some((
                vec![
                    (Resource::Scrap, 1200),
                    (Resource::Cells, 800),
                    (Resource::Components, 300),
                ],
                Some("fort"),
            )),
            "castle" => Some((
                vec![
                    (Resource::Scrap, 2000),
                    (Resource::Cells, 1200),
                    (Resource::Components, 600),
                ],
                Some("citadel"),
            )),
            // M16-T1: the dwellings for the upper half of the ladder. Each one
            // needs the barracks: a town sells its first rank before its third.
            "kennel" => Some((
                vec![(Resource::Scrap, 700), (Resource::Cells, 400)],
                Some("barracks"),
            )),
            "den" => Some((
                vec![
                    (Resource::Scrap, 900),
                    (Resource::Cells, 500),
                    (Resource::Components, 150),
                ],
                Some("barracks"),
            )),
            "crypt" => Some((
                vec![
                    (Resource::Scrap, 900),
                    (Resource::Cells, 500),
                    (Resource::Components, 150),
                ],
                Some("barracks"),
            )),
            // M19-T3: the mage guild chain — its level caps what a visiting hero
            // can learn, so the three tiers are three ceilings.
            // M30-T3: the blacksmith sells the machines.
            "blacksmith" => Some((vec![(Resource::Scrap, 800), (Resource::Cells, 400)], None)),
            // M29-T1: rungs four and five, one pair per faction.
            "foundry" => Some((
                vec![
                    (Resource::Scrap, 1200),
                    (Resource::Cells, 600),
                    (Resource::Components, 200),
                ],
                None,
            )),
            "pit" => Some((
                vec![
                    (Resource::Scrap, 1200),
                    (Resource::Cells, 600),
                    (Resource::Components, 200),
                ],
                None,
            )),
            "arsenal" => Some((
                vec![
                    (Resource::Scrap, 2000),
                    (Resource::Cells, 1000),
                    (Resource::Components, 400),
                ],
                Some("foundry"),
            )),
            "spire" => Some((
                vec![
                    (Resource::Scrap, 2000),
                    (Resource::Cells, 1000),
                    (Resource::Components, 400),
                ],
                Some("pit"),
            )),
            // M26-T1: the market converts between resources, 2:1.
            "marketplace" => Some((vec![(Resource::Scrap, 500), (Resource::Cells, 200)], None)),
            // M21-T2 (core half): the forge converts, it does not earn.
            "forge" => Some((
                vec![(Resource::Scrap, 600), (Resource::Components, 300)],
                Some("barracks"),
            )),
            "mage_guild" => Some((vec![(Resource::Scrap, 400), (Resource::Cells, 250)], None)),
            "mage_guild_2" => Some((
                vec![
                    (Resource::Scrap, 800),
                    (Resource::Cells, 500),
                    (Resource::Components, 200),
                ],
                Some("mage_guild"),
            )),
            "mage_guild_3" => Some((
                vec![
                    (Resource::Scrap, 1400),
                    (Resource::Cells, 900),
                    (Resource::Components, 400),
                ],
                Some("mage_guild_2"),
            )),
            _ => None,
        }
    }

    fn afford(player: &Player, cost: &[(Resource, u16)]) -> bool {
        cost.iter().all(|(res, amount)| player.has(*res, *amount))
    }

    fn pay(player: &mut Player, cost: &[(Resource, u16)]) {
        for (res, amount) in cost {
            player.charge(*res, *amount);
        }
    }

    /// M11-T1: a build ENQUEUES. The price is committed at queue time
    /// (HoMM3-style: one construction per day, no refunds); the day rollover
    /// completes the queue (see apply_end_turn).
    pub fn build(&mut self, player_id: u8, building: &str) -> Result<(), Reject> {
        if self.winner.is_some() {
            return Err(Reject::GameOver);
        }
        if self.current_player() != player_id {
            return Err(Reject::NotYourTurn);
        }
        let Some((cost, prerequisite)) = Self::building_spec(building) else {
            return Err(Reject::UnknownBuilding);
        };
        let town = self
            .towns
            .iter_mut()
            .find(|t| t.owner == player_id)
            .ok_or(Reject::UnknownBuilding)?;
        if let Some(pre) = prerequisite {
            if !town.buildings.contains(&pre) {
                return Err(Reject::MissingPrerequisite);
            }
        }
        if town.buildings.contains(&building) {
            return Err(Reject::AlreadyBuilt); // a retry of a finished build
        }
        if town.build_queue.is_some() {
            return Err(Reject::QueueBusy); // one construction per day
        }
        if !Self::afford(
            self.players.iter().find(|p| p.id == player_id).unwrap(),
            &cost,
        ) {
            return Err(Reject::NotEnoughResources);
        }
        let player = self.players.iter_mut().find(|p| p.id == player_id).unwrap();
        Self::pay(player, &cost);
        town.build_queue = Some(Self::static_building_name(building));
        Ok(())
    }

    /// &'static names come straight from the catalog strings. A new catalog
    /// entry needs an arm HERE as well as in `building_spec`.
    fn static_building_name(building: &str) -> &'static str {
        match building {
            "town_hall" => "town_hall",
            "city_hall" => "city_hall",
            "capital" => "capital",
            "barracks" => "barracks",
            "archery_range" => "archery_range",
            "fort" => "fort",
            "citadel" => "citadel",
            "castle" => "castle",
            "kennel" => "kennel",
            "den" => "den",
            "crypt" => "crypt",
            "forge" => "forge",
            "marketplace" => "marketplace",
            "foundry" => "foundry",
            "pit" => "pit",
            "arsenal" => "arsenal",
            "spire" => "spire",
            "blacksmith" => "blacksmith",
            "mage_guild" => "mage_guild",
            "mage_guild_2" => "mage_guild_2",
            "mage_guild_3" => "mage_guild_3",
            _ => unreachable!(),
        }
    }

    /// Recruits `count` units into the town garrison (cost from the player's cells).
    /// M21-T1: the forge turns `count` of a stack into its upgraded kind, paid
    /// per creature. The hero must stand in its own town — the forge is there.
    pub fn upgrade(&mut self, player_id: u8, kind: &str, count: u16) -> Result<Vec<Event>, Reject> {
        if self.winner.is_some() {
            return Err(Reject::GameOver);
        }
        if self.current_player() != player_id {
            return Err(Reject::NotYourTurn);
        }
        let Some(to) = unit_upgrade(kind) else {
            return Err(Reject::UnknownUnit);
        };
        let price = upgrade_price(kind).ok_or(Reject::UnknownUnit)?;
        if u32::from(price) * u32::from(count) > u32::from(u16::MAX) {
            return Err(Reject::NotEnoughResources);
        }
        let town = self
            .towns
            .iter()
            .find(|t| t.owner == player_id)
            .ok_or(Reject::NotInTown)?;
        if !town.buildings.contains(&"forge") {
            return Err(Reject::NotUnlocked);
        }
        let town_pos = town.pos;
        let hero = self
            .players
            .iter()
            .find(|p| p.id == player_id)
            .and_then(|p| p.first_hero())
            .ok_or(Reject::UnknownHero)?;
        if hero.pos != town_pos {
            return Err(Reject::NotInTown);
        }
        let have = hero
            .army
            .iter()
            .find(|s| s.unit.kind == kind)
            .map(|s| s.count)
            .unwrap_or(0);
        if have == 0 || count > have {
            return Err(Reject::NotAvailable);
        }
        let total = price.saturating_mul(count);
        if !Self::afford(
            self.players.iter().find(|p| p.id == player_id).unwrap(),
            &[(Resource::Scrap, total)],
        ) {
            return Err(Reject::NotEnoughResources);
        }
        let player = self.players.iter_mut().find(|p| p.id == player_id).unwrap();
        Self::pay(player, &[(Resource::Scrap, total)]);
        let hero = player.first_hero_mut().ok_or(Reject::UnknownHero)?;
        // Take the count off the old stack (dropping it when it empties) and
        // merge the new kind in, one stack per kind like `add_units`.
        if let Some(i) = hero.army.iter().position(|s| s.unit.kind == kind) {
            hero.army[i].count -= count;
            if hero.army[i].count == 0 {
                hero.army.remove(i);
            }
        }
        match hero.army.iter_mut().find(|s| s.unit.kind == to.kind) {
            Some(stack) => stack.count += count,
            None => hero.army.push(HeroStack { unit: to, count }),
        }
        Ok(vec![Event::Upgraded {
            player: player_id,
            from: kind.to_string(),
            to: to.kind.to_string(),
            count,
        }])
    }

    /// M24-T1: the kinds a town's faction sells, once the dwelling that sells
    /// them stands. The ONE place both the recruit gate and the view read.
    pub fn sellable_kinds(&self, faction: Faction, town: &Town) -> Vec<String> {
        unit_kinds()
            .iter()
            .filter(|kind| faction_of_kind(kind) == Some(faction))
            .filter(|kind| {
                unit_tier(kind)
                    .and_then(|t| t.unlocks)
                    .is_some_and(|b| town.buildings.contains(&b))
            })
            .map(|kind| (*kind).to_string())
            .collect()
    }

    /// M22-T3: pillage pays a player scrap out of a won battle, beside the loot
    /// the battle already granted.
    pub fn grant_scrap(&mut self, player_id: u8, scrap: u16) {
        if let Some(p) = self.players.iter_mut().find(|p| p.id == player_id) {
            p.scrap = p.scrap.saturating_add(scrap);
        }
    }

    pub fn recruit(&mut self, player_id: u8, unit_kind: &str, count: u16) -> Result<(), Reject> {
        if self.winner.is_some() {
            return Err(Reject::GameOver);
        }
        if self.current_player() != player_id {
            return Err(Reject::NotYourTurn);
        }
        let Some(tier) = unit_tier(unit_kind) else {
            return Err(Reject::UnknownUnit);
        };
        let Some(unlocking) = tier.unlocks else {
            return Err(Reject::NotUnlocked); // a known kind with no dwelling yet
        };
        let price = tier.price;
        // Reject totals the u16 bill cannot represent at full price.
        if u32::from(price) * u32::from(count) > u32::from(u16::MAX) {
            return Err(Reject::NotEnoughResources);
        }
        let town = self
            .towns
            .iter_mut()
            .find(|t| t.owner == player_id)
            .ok_or(Reject::UnknownUnit)?;
        if !town.buildings.contains(&unlocking) {
            return Err(Reject::NotUnlocked);
        }
        // M24-T1: a town sells ITS line and nothing else.
        if faction_of_kind(unit_kind) != Some(town.faction) {
            return Err(Reject::ForeignFaction);
        }
        let have = town
            .available
            .iter()
            .find(|s| s.unit.kind == unit_kind)
            .map(|s| s.count)
            .unwrap_or(0);
        if count > have {
            return Err(Reject::NotAvailable); // the pool bounds one day's buying
        }
        let total = price.saturating_mul(count);
        if !Self::afford(
            self.players.iter().find(|p| p.id == player_id).unwrap(),
            &[(Resource::Cells, total)],
        ) {
            return Err(Reject::NotEnoughResources);
        }
        let player = self.players.iter_mut().find(|p| p.id == player_id).unwrap();
        Self::pay(player, &[(Resource::Cells, total)]);
        if let Some(e) = town.available.iter_mut().find(|s| s.unit.kind == unit_kind) {
            e.count -= count; // the gate above guarantees the pool can pay
        }
        town.add_to_garrison(unit_kind, count);
        Ok(())
    }

    /// M11-T2: moves `count` of `unit_kind` between the acting player's hero
    /// army and the garrison of THEIR town, standing in it — HoMM3's transfer
    /// dialog: whole stacks or a split, both directions, merged by kind.
    pub fn garrison_transfer(
        &mut self,
        player_id: u8,
        to_garrison: bool,
        unit_kind: &str,
        count: u16,
    ) -> Result<(), Reject> {
        if self.winner.is_some() {
            return Err(Reject::GameOver);
        }
        if self.current_player() != player_id {
            return Err(Reject::NotYourTurn);
        }
        if ![
            "riflemen",
            "raiders",
            "archers",
            "wolves",
            "scavengers",
            "ghouls",
        ]
        .contains(&unit_kind)
        {
            return Err(Reject::UnknownUnit); // unit_kind() falls back to riflemen
        }
        let hero_pos = self
            .players
            .iter()
            .find(|p| p.id == player_id)
            .and_then(|p| p.first_hero())
            .map(|h| h.pos)
            .ok_or(Reject::UnknownHero)?;
        let town_pos = self
            .towns
            .iter()
            .find(|t| t.owner == player_id)
            .map(|t| t.pos)
            .ok_or(Reject::NotInTown)?;
        if hero_pos != town_pos {
            return Err(Reject::NotInTown);
        }
        if count == 0 {
            return Ok(()); // mirrors add_to_garrison: no phantom stacks
        }
        if to_garrison {
            let hero = self
                .players
                .iter_mut()
                .find(|p| p.id == player_id)
                .and_then(|p| p.first_hero_mut())
                .ok_or(Reject::UnknownHero)?;
            let (_, moved) =
                Self::take_stacks(&mut hero.army, unit_kind, count).ok_or(Reject::UnknownUnit)?;
            let town = self
                .towns
                .iter_mut()
                .find(|t| t.owner == player_id)
                .ok_or(Reject::NotInTown)?;
            town.add_to_garrison(unit_kind, moved);
        } else {
            let army_full = {
                let hero = self
                    .players
                    .iter()
                    .find(|p| p.id == player_id)
                    .and_then(|p| p.first_hero())
                    .ok_or(Reject::UnknownHero)?;
                hero.army.len() >= 7 && !hero.army.iter().any(|s| s.unit.kind == unit_kind)
            };
            let town = self
                .towns
                .iter_mut()
                .find(|t| t.owner == player_id)
                .ok_or(Reject::NotInTown)?;
            if !town.garrison.iter().any(|s| s.unit.kind == unit_kind) {
                return Err(Reject::UnknownUnit);
            }
            if army_full {
                return Err(Reject::ArmyFull); // add_units would drop them
            }
            let (unit, moved) = Self::take_stacks(&mut town.garrison, unit_kind, count)
                .ok_or(Reject::UnknownUnit)?;
            self.add_units(player_id, unit, moved);
        }
        Ok(())
    }

    /// Pulls `count` (clamped to what the stack holds) off `stacks`, dropping a
    /// stack it empties. None when no stack of that kind exists.
    fn take_stacks(stacks: &mut Vec<HeroStack>, kind: &str, count: u16) -> Option<(Unit, u16)> {
        let i = stacks.iter().position(|s| s.unit.kind == kind)?;
        let moved = count.min(stacks[i].count);
        let unit = stacks[i].unit;
        stacks[i].count -= moved;
        if stacks[i].count == 0 {
            stacks.remove(i);
        }
        Some((unit, moved))
    }

    /// Awards a battle winner's hero XP: one point per 10 hit points the loser
    /// deployed. Level thresholds are 50 x triangular (50, 150, 300); every
    /// level grants +1/+1 to the hero's stacks (issue #38).
    pub fn award_xp(&mut self, player_id: u8, dead_pool: u64) -> Vec<Event> {
        // A won battle pays a tenth of the slain pool; M20-T2's chest pays its
        // own number straight — both land through `grant_xp`.
        self.grant_xp(player_id, dead_pool / 10)
    }

    /// M20-T2: adds experience and queues the level-up offers it crosses. ONE
    /// place, so the battle path and the chest path can never drift.
    pub fn grant_xp(&mut self, player_id: u8, xp: u64) -> Vec<Event> {
        let mut events = vec![];
        let Some(hero) = self
            .players
            .iter_mut()
            .find(|p| p.id == player_id)
            .and_then(|p| p.first_hero_mut())
        else {
            return events;
        };
        hero.xp += xp;
        let next = level_for_xp(hero.xp);
        if next > hero.level {
            // M17-T2: each threshold crossed becomes an offer the player answers;
            // the level itself goes up now, the stat only on the pick.
            for level in (hero.level + 1)..=next {
                let options = levelup_options(hero, level);
                hero.pending.push(LevelUpOffer { level, options });
            }
            hero.level = next;
            events.push(Event::HeroLeveledUp {
                hero: hero.name.clone(),
                level: next,
            });
        }
        events
    }

    /// M15-T1: a won siege (or an undefended town) changes hands. HoMM3 keeps
    /// what the town HAS — buildings and the dwelling pool — and loses what it
    /// was doing: the defending garrison dies and a half-built construction is
    /// abandoned.
    /// M28-T1: the scenario's own win condition, checked after the things that
    /// can satisfy it. `winner` is set once and never rewritten.
    pub fn check_objective(&mut self) -> Vec<Event> {
        if self.winner.is_some() {
            return vec![];
        }
        if let Some(Objective::CaptureTown { pos: at, from }) = self.objective {
            if let Some(t) = self.towns.iter().find(|t| t.pos == at) {
                let owner = t.owner;
                if owner == from {
                    return vec![]; // still theirs: nothing has been taken
                }
                self.winner = Some(owner);
                self.win_reason = Some("you took the town".to_string());
                return vec![Event::ObjectiveMet {
                    player: owner,
                    why: "you took the town".to_string(),
                }];
            }
        }
        vec![]
    }

    /// M28-T1: the clock. Called on every day roll: past the limit, the match is
    /// decided on `score_of` — one function, deterministic, no tie-break by luck.
    pub fn check_clock(&mut self) -> Vec<Event> {
        if self.winner.is_some() {
            return vec![];
        }
        let Some(limit) = self.day_limit else {
            return vec![];
        };
        if self.day > limit {
            let a = self.score_of(1);
            let b = self.score_of(2);
            let winner = if a >= b { 1 } else { 2 };
            self.winner = Some(winner);
            self.win_reason = Some(format!("out of time — p1 {a} to p2 {b}",));
            return vec![Event::OutOfTime { winner }];
        }
        vec![]
    }

    /// M28-T1: what a seat is worth when the clock runs out: towns a thousand,
    /// creatures half their price, resources a tenth. One place, so a replay and
    /// the live match agree.
    pub fn score_of(&self, player_id: u8) -> u32 {
        let mut score = 0u32;
        score += 1000 * self.towns.iter().filter(|t| t.owner == player_id).count() as u32;
        if let Some(p) = self.players.iter().find(|p| p.id == player_id) {
            for h in &p.heroes {
                for s in &h.army {
                    let price = unit_tier(s.unit.kind).map(|t| t.price).unwrap_or(0);
                    score += u32::from(price) * u32::from(s.count) / 2;
                }
            }
            score += (p.scrap + p.cells + p.components) as u32 / 10;
        }
        score
    }

    /// M28-T1: the line the HUD shows.
    pub fn objective_text(&self) -> Option<String> {
        let obj = self.objective?;
        Some(match obj {
            Objective::CaptureTown { .. } => "take the enemy town".to_string(),
        })
    }

    pub fn capture_town(&mut self, pos: Pos, player_id: u8) -> Vec<Event> {
        let mut loser = None;
        if let Some(t) = self.towns.iter_mut().find(|t| t.pos == pos) {
            loser = Some(t.owner);
            t.owner = player_id;
            t.garrison.clear();
            t.build_queue = None;
        }
        self.reveal(); // the new owner's sight follows the town
        let mut events = vec![Event::TownCaptured {
            pos,
            player: player_id,
        }];
        // A hero-less seat that just lost its town has nothing left (M15-T3).
        if let Some(loser) = loser {
            if loser != player_id {
                events.extend(self.settle_alive(loser));
            }
        }
        // M28-T1: a capture may be the scenario's goal.
        if self.winner.is_none() {
            events.extend(self.check_objective());
        }
        events
    }

    /// M15-T3: a seat that lost its hero is out only when it has nothing left —
    /// a town keeps you in the game, because it hires the next hero.
    pub fn hire_hero(&mut self, player_id: u8) -> Result<Vec<Event>, Reject> {
        if self.winner.is_some() {
            return Err(Reject::GameOver);
        }
        if self.current_player() != player_id {
            return Err(Reject::NotYourTurn);
        }
        // M27-T1: a seat fields a roster — the cap, not the first hero, is the
        // gate. `HasHero` stays for the older "one hero" callers.
        if self
            .players
            .iter()
            .find(|p| p.id == player_id)
            .is_some_and(|p| p.heroes.len() >= MAX_HEROES)
        {
            return Err(Reject::HeroCap);
        }
        let Some(pos) = self
            .towns
            .iter()
            .find(|t| t.owner == player_id)
            .map(|t| t.pos)
        else {
            return Err(Reject::NoTown);
        };
        let cost = [(Resource::Cells, 60), (Resource::Scrap, 100)];
        let name = hero_name(&self.players).to_string();
        let player = self.players.iter_mut().find(|p| p.id == player_id).unwrap();
        if !Self::afford(player, &cost) {
            return Err(Reject::NotEnoughResources);
        }
        Self::pay(player, &cost);
        let hero = Hero::new(&name, player_id, pos);
        player.heroes.push(hero);
        Ok(vec![Event::HeroHired {
            player: player_id,
            hero: name,
        }])
    }

    /// Removes the hero of `player_id` (it lost a battle) and applies elimination.
    pub fn kill_hero(&mut self, player_id: u8) -> Vec<Event> {
        let name = self
            .players
            .iter()
            .find(|p| p.id == player_id)
            .and_then(|p| p.first_hero())
            .map(|h| h.name.clone());
        match name {
            Some(name) => self.kill_hero_named(&name),
            None => {
                let mut events = vec![];
                events.extend(self.settle_alive(player_id));
                events
            }
        }
    }

    /// M32-T1: a hero that leaves a battle keeps its skin and loses its army —
    /// it lands on the seat's NEAREST owned town (Manhattan, ties by x then y,
    /// so the destination is deterministic). With no town there is nowhere to
    /// go, so the hero dies and `settle_alive` decides the seat, exactly like a
    /// lost battle.
    pub fn retreat_hero(&mut self, player_id: u8) -> Vec<Event> {
        let from = self
            .players
            .iter()
            .find(|p| p.id == player_id)
            .and_then(|p| p.first_hero())
            .map(|h| h.pos);
        let Some(from) = from else {
            return self.settle_alive(player_id);
        };
        let dest = self
            .towns
            .iter()
            .filter(|t| t.owner == player_id)
            .map(|t| t.pos)
            .min_by_key(|p| (p.x.abs_diff(from.x) + p.y.abs_diff(from.y), p.x, p.y));
        let Some(dest) = dest else {
            let name = self
                .players
                .iter()
                .find(|p| p.id == player_id)
                .and_then(|p| p.first_hero())
                .map(|h| h.name.clone())
                .expect("retreat_hero read a hero above");
            return self.kill_hero_named(&name);
        };
        let mut events = vec![];
        if let Some(p) = self.players.iter_mut().find(|p| p.id == player_id) {
            if let Some(h) = p.first_hero_mut() {
                h.army.clear();
                h.pos = dest;
                events.push(Event::HeroMoved {
                    hero: h.name.clone(),
                    walked: vec![],
                    mp_left: h.movement_points,
                });
            }
        }
        self.reveal();
        events
    }

    /// M27-T1: one hero falls; the seat lives on with the rest of its roster.
    pub fn kill_hero_named(&mut self, name: &str) -> Vec<Event> {
        let mut events = vec![];
        let owner = self
            .players
            .iter()
            .find(|p| p.hero(name).is_some())
            .map(|p| p.id);
        if let Some(p) = self.players.iter_mut().find(|p| p.hero(name).is_some()) {
            p.heroes.retain(|h| h.name != name);
            events.push(Event::HeroLost {
                hero: name.to_string(),
            });
        }
        if let Some(player_id) = owner {
            events.extend(self.settle_alive(player_id));
        }
        events
    }

    #[allow(dead_code)]
    fn kill_hero_legacy(&mut self, player_id: u8) -> Vec<Event> {
        let mut events = vec![];
        let name = self
            .players
            .iter()
            .find(|p| p.id == player_id)
            .and_then(|p| p.first_hero())
            .map(|h| h.name.clone());
        if let Some(p) = self.players.iter_mut().find(|p| p.id == player_id) {
            p.heroes.clear();
        }
        if let Some(name) = name {
            events.push(Event::HeroLost { hero: name });
        }
        events.extend(self.settle_alive(player_id));
        events
    }

    /// M15-T3: a seat is out only with no hero AND no town — losing the hero of
    /// a landowner leaves it alive to hire another.
    fn settle_alive(&mut self, player_id: u8) -> Vec<Event> {
        let has_hero = self
            .players
            .iter()
            .find(|p| p.id == player_id)
            .is_some_and(|p| !p.heroes.is_empty());
        let has_town = self.towns.iter().any(|t| t.owner == player_id);
        if has_hero || has_town {
            return vec![];
        }
        self.eliminate(player_id)
    }

    fn eliminate(&mut self, player_id: u8) -> Vec<Event> {
        let p = self.players.iter_mut().find(|p| p.id == player_id).unwrap();
        p.alive = false;
        let mut events = vec![Event::PlayerEliminated { player: player_id }];
        let alive: Vec<u8> = self
            .players
            .iter()
            .filter(|p| p.alive)
            .map(|p| p.id)
            .collect();
        if alive.len() == 1 {
            let winner = alive[0];
            self.winner = Some(winner);
            events.push(Event::GameOver { winner });
        }
        events
    }
}

/// Weighted Dijkstra over orthogonal steps on the MAP_W x MAP_H grid; `blocked`
/// tiles are impassable and `cost_of` prices a step (None = impassable too).
/// Returns (total cost, steps). Equal-cost ties keep the first discovery,
/// keeping the walker's choice deterministic.
pub(crate) fn shortest_path(
    from: Pos,
    to: Pos,
    blocked: &[Pos],
    cost_of: &impl Fn(Pos) -> Option<u16>,
) -> Option<(u32, Vec<Pos>)> {
    if from == to {
        return Some((0, vec![]));
    }
    let tiles = MAP_W as usize * MAP_H as usize;
    let mut dist: Vec<u32> = vec![u32::MAX; tiles];
    let mut prev: Vec<Option<Pos>> = vec![None; tiles];
    // Equal-cost ties pop in the former BFS (FIFO) order: the discovery
    // sequence rides in the heap key.
    let mut discovered: u32 = 0;
    let mut heap = std::collections::BinaryHeap::new();
    dist[tile_index(from.x, from.y)] = 0;
    discovered += 1;
    heap.push(std::cmp::Reverse((0u32, discovered - 1, from.x, from.y)));
    while let Some(std::cmp::Reverse((d, _s, x, y))) = heap.pop() {
        if d > dist[tile_index(x, y)] {
            continue; // stale entry
        }
        let p = Pos { x, y };
        if p == to {
            break;
        }
        // Eight neighbours (M13-T2): a diagonal charges 141% of its destination
        // and is refused when BOTH orthogonal tiles it squeezes between are
        // impassable (HoMM3: no corner cutting through a wall or a stack).
        for (dx, dy) in [
            (-1i8, 0i8),
            (1, 0),
            (0, -1),
            (0, 1),
            (-1, -1),
            (-1, 1),
            (1, -1),
            (1, 1),
        ] {
            let nx = x as i8 + dx;
            let ny = y as i8 + dy;
            if !(0..MAP_W as i8).contains(&nx) || !(0..MAP_H as i8).contains(&ny) {
                continue;
            }
            let nxt = Pos {
                x: nx as u8,
                y: ny as u8,
            };
            if visited_blocked(nxt, blocked) && nxt != to {
                continue;
            }
            let Some(base) = cost_of(nxt) else {
                continue;
            };
            let diagonal = dx != 0 && dy != 0;
            if diagonal {
                let shut = |p: Pos| visited_blocked(p, blocked) || cost_of(p).is_none();
                let across_x = Pos { x: nx as u8, y };
                let across_y = Pos { x, y: ny as u8 };
                if shut(across_x) && shut(across_y) {
                    continue;
                }
            }
            let step = if diagonal {
                base * DIAGONAL_PCT / 100
            } else {
                base
            };
            let nd = d + u32::from(step);
            if nd < dist[tile_index(nx as u8, ny as u8)] {
                dist[tile_index(nx as u8, ny as u8)] = nd;
                prev[tile_index(nx as u8, ny as u8)] = Some(p);
                discovered += 1;
                heap.push(std::cmp::Reverse((nd, discovered - 1, nx as u8, ny as u8)));
            }
        }
    }
    if dist[tile_index(to.x, to.y)] == u32::MAX {
        return None;
    }
    let cost = dist[tile_index(to.x, to.y)];
    let mut path = vec![];
    let mut cur = to;
    while cur != from {
        path.push(cur);
        // A gap in the parent chain would loop over the grid: bail out.
        cur = prev[tile_index(cur.x, cur.y)]?;
    }
    path.reverse();
    Some((cost, path))
}

/// A pre-M13 snapshot carries no dims: default to the home grid it was cut
/// from, NOT to 0 (which would reserialize as a 0x0 map over 256 marks).
fn default_map_dim() -> u8 {
    HOME_SIZE
}

fn visited_blocked(p: Pos, blocked: &[Pos]) -> bool {
    blocked.contains(&p)
}

#[cfg(test)]
mod retreat_tests {
    use super::*;

    #[test]
    fn a_retreat_goes_home_empty_to_an_owned_town() {
        // M32-T1: the hero keeps its skin, loses its army, and lands on a town
        // its seat owns.
        let mut m = Match::new_two_players();
        let town = m
            .towns
            .iter()
            .find(|t| t.owner == 1)
            .map(|t| t.pos)
            .expect("player 1 starts with a town");
        let name = m.players[0].heroes[0].name.clone();
        m.hero_mut(&name).pos = Pos { x: 9, y: 4 };
        let events = m.retreat_hero(1);
        let hero = m.hero(&name);
        assert!(hero.army.is_empty(), "the army is lost, the hero is not");
        assert_eq!(hero.pos, town, "the hero walks home");
        assert!(
            events
                .iter()
                .any(|e| matches!(e, Event::HeroMoved { hero: h, .. } if h == &name)),
            "the seat is told the hero walked: {events:?}"
        );
    }

    #[test]
    fn a_landless_retreat_kills_the_hero() {
        // With no town there is nowhere to run: the hero dies and a seat with
        // nothing else is out, exactly like a lost battle.
        let mut m = Match::new_two_players();
        m.towns.retain(|t| t.owner != 1);
        let name = m.players[0].heroes[0].name.clone();
        let events = m.retreat_hero(1);
        assert!(
            m.players[0].heroes.iter().all(|h| h.name != name),
            "no town, no hero: {events:?}"
        );
        assert!(!m.players[0].alive, "a seat with nothing left is out");
    }
}

#[cfg(test)]
mod numeric_bounds_tests {
    use super::*;

    #[test]
    fn a_snapshot_without_map_dims_deserializes_as_the_home_grid() {
        // Pre-M13 payloads carry the 256-mark terrain string and no dims: they
        // must not come back as a 0x0 map (review finding on PR #95).
        let mut v = Match::new_two_players().view_for("m13", 60, 1);
        v.terrain = Some(".".repeat(256));
        let mut json = serde_json::to_value(&v).unwrap();
        json.as_object_mut().unwrap().remove("map_w");
        json.as_object_mut().unwrap().remove("map_h");
        let back: MatchView = serde_json::from_value(json).unwrap();
        assert_eq!((back.map_w, back.map_h), (HOME_SIZE, HOME_SIZE));
    }

    #[test]
    fn recruit_rejects_a_bill_beyond_the_u16_total() {
        // The overflow guard fires before any unlock/stock check: 30 * 4000
        // cannot fit u16 even at max stock.
        let mut m = Match::new_two_players();
        assert_eq!(
            m.recruit(1, "raiders", 4000),
            Err(Reject::NotEnoughResources)
        );
    }

    #[test]
    fn zero_count_recruit_checks_the_unlock_gate() {
        let mut m = Match::new_two_players();
        // A zero count must not bypass the gating: village_hell... village_hall
        // unlocks nothing, so raiders stay locked even at zero cost.
        assert_eq!(m.recruit(1, "raiders", 0), Err(Reject::NotUnlocked));
    }

    #[test]
    fn a_standard_seeded_hero_starts_on_its_own_allowance() {
        // M18-T4: the seed adds archers (speed 3) AFTER Hero::new computed the
        // pool from riflemen alone, so day 1 shipped 1560 for a 1500 hero.
        let mut m = Match::new_two_players();
        m.seed_standard();
        for p in &m.players {
            if let Some(h) = p.first_hero() {
                assert_eq!(
                    h.movement_points,
                    h.daily_allowance(),
                    "{} starts day 1 on someone else's allowance",
                    h.name
                );
            }
        }
    }

    #[test]
    fn neutral_stacks_carry_their_unit_kind_to_the_view() {
        let mut m = Match::new_two_players();
        m.place_neutral(WOLF, 3, Pos { x: 3, y: 3 });
        let v = m.view_for("f", 30, 1);
        assert_eq!(v.neutrals[0].kind, "wolves");
        assert_eq!(v.neutrals[0].count, 3);
    }

    #[test]
    fn the_unit_ladder_is_monotonic_and_builds_on_real_buildings() {
        // A row added out of order (a level-2 kind cheaper than a level-1) or
        // pointing at a building that does not exist must fail here, not at
        // the player's town screen.
        let kinds = [
            "riflemen",
            "raiders",
            "archers",
            "scavengers",
            "wolves",
            "ghouls",
        ];
        for kind in kinds {
            let tier = unit_tier(kind).expect("every seeded kind has a tier");
            assert!(
                tier.growth > 0 && tier.price > 0,
                "{kind} needs growth+price"
            );
            if let Some(building) = tier.unlocks {
                assert!(
                    Match::building_spec(building).is_some(),
                    "{kind} unlocks unknown building {building}"
                );
            }
            for other in kinds {
                let o = unit_tier(other).unwrap();
                if o.level > tier.level {
                    assert!(o.price > tier.price, "{other} must cost more than {kind}");
                    assert!(o.growth < tier.growth, "{other} must grow slower");
                }
            }
        }
    }

    /// M21-T1: the forge's menu is the owner's view only, and it names the price.
    #[test]
    fn the_forge_menu_rides_the_owners_view() {
        let mut m = Match::new_two_players();
        let before = m.view_for("m", 60, 1);
        assert!(before.upgrades.is_empty(), "no forge, no menu");
        m.towns[0].buildings.push("forge");
        let after = m.view_for("m", 60, 1);
        let row = after
            .upgrades
            .iter()
            .find(|u| u.from == "riflemen")
            .expect("the forge sells the riflemen upgrade");
        assert_eq!((row.to.as_str(), row.price), ("veterans", 40));
        let enemy = m.view_for("m", 60, 2);
        assert!(enemy.upgrades.is_empty(), "another seat sees no menu");
    }

    #[test]
    fn seed_standard_variates_neutral_kinds() {
        let mut m = Match::new_two_players();
        m.seed_standard();
        // The SEED, not the view: fog (M13-T3) withholds everything outside
        // player 1's sight, so the view only carries the one in-sight stack.
        let kinds: Vec<&str> = m.neutrals.iter().map(|n| n.unit.kind).collect();
        assert!(kinds.contains(&"raiders"), "got {kinds:?}");
        assert!(kinds.contains(&"wolves"), "got {kinds:?}");
        assert!(kinds.contains(&"archers"), "got {kinds:?}");
        assert!(kinds.contains(&"scavengers"), "got {kinds:?}");
        assert!(kinds.contains(&"ghouls"), "got {kinds:?}");
        // M21-T3: the far half carries the upgraded kinds.
        assert!(kinds.contains(&"dire wolves"), "got {kinds:?}");
        assert!(kinds.contains(&"revenants"), "got {kinds:?}");
        assert_eq!(kinds.len(), 7, "seven seeded neutrals, got {kinds:?}");
        // The new kinds sit exactly where seeded (M10-T2).
        let at = |x: u8, y: u8| {
            m.neutrals
                .iter()
                .find(|n| n.pos.x == x && n.pos.y == y)
                .map(|n| n.unit.kind)
        };
        assert_eq!(at(2, 9), Some("scavengers"));
        assert_eq!(at(13, 6), Some("ghouls"));
        assert_eq!(at(12, 16), Some("dire wolves"));
        assert_eq!(at(16, 8), Some("revenants"));
    }

    #[test]
    fn fog_withholds_neutrals_but_remembers_piles() {
        let mut m = Match::new_two_players();
        // The home town keeps its own radius of sight forever, so the
        // remembered-then-forgotten case lives OUT in the wilds: walk there,
        // place the two things, then walk back west.
        m.apply(Intent::Move {
            hero: "Ash".into(),
            dest: Pos { x: 14, y: 0 },
        })
        .expect("a walk north");
        m.place_pile(Resource::Scrap, 30, Pos { x: 14, y: 2 });
        m.place_neutral(WOLF, 3, Pos { x: 14, y: 3 });
        let near = m.view_for("f", 30, 1);
        assert_eq!(near.piles.len(), 1, "the pile is in sight");
        assert_eq!(near.neutrals.len(), 1, "the wolves are in sight");
        m.hero_mut("Ash").movement_points = 2000;
        m.apply(Intent::Move {
            hero: "Ash".into(),
            dest: Pos { x: 7, y: 0 },
        })
        .expect("a walk back west");
        let far = m.view_for("f", 30, 1);
        assert_eq!(far.piles.len(), 1, "the pile is remembered");
        assert!(far.neutrals.is_empty(), "the wolves drop out of sight");
        assert!(far
            .players
            .iter()
            .find(|p| p.id == 2)
            .unwrap()
            .hero
            .is_none());
    }
}
