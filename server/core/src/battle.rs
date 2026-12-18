//! The tactical battle board (M2): pure, deterministic, no wall time — like `game`.

use crate::game::Unit;

pub const BATTLE_COLS: u8 = 15;
pub const BATTLE_ROWS: u8 = 11;

/// Pointy-top hex, odd-r offset coordinates (odd rows shifted right).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Hex {
    pub col: u8,
    pub row: u8,
}

#[derive(Debug)]
pub struct BattleStack {
    pub unit: Unit,
    pub count: u16,
    pub side: u8, // 0 attacker, 1 defender
    pub pos: Hex,
}

#[derive(Debug)]
pub struct Battle {
    pub stacks: Vec<BattleStack>,
    queue: Vec<usize>,
}

impl Battle {
    /// Deploys stacks in their side's first/last column, vertically centered, and
    /// builds the round-1 initiative queue (speed desc, attackers first on ties).
    pub fn new(attacker: Vec<(u16, Unit)>, defender: Vec<(u16, Unit)>) -> Self {
        let mut stacks = vec![];
        for (side, army) in [(0u8, &attacker), (1u8, &defender)] {
            let n = army.len() as i32;
            let col = if side == 0 { 0 } else { BATTLE_COLS - 1 };
            for (i, (count, unit)) in army.iter().enumerate() {
                let dy = i as i32 - (n - 1) / 2;
                let row = 5 + dy;
                stacks.push(BattleStack {
                    unit: *unit,
                    count: *count,
                    side,
                    pos: Hex {
                        col,
                        row: row.clamp(0, BATTLE_ROWS as i32 - 1) as u8,
                    },
                });
            }
        }
        let mut order: Vec<usize> = (0..stacks.len()).collect();
        order.sort_by_key(|&i| std::cmp::Reverse(stacks[i].unit.speed));
        // Stable sort keeps attacker stacks (lower index) ahead on equal speed.
        Self {
            stacks,
            queue: order,
        }
    }

    /// Round-1 acting order (speed desc, attacker first on ties).
    pub fn round1_order(&self) -> Vec<&BattleStack> {
        self.queue.iter().map(|&i| &self.stacks[i]).collect()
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
        _ => crate::game::RIFLEMAN,
    }
}
