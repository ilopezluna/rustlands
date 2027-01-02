//! Pure, deterministic game logic for rustlands. Zero I/O — transport lives in other crates.

pub mod battle;
pub mod bot;
pub mod game;

use crate::battle::{BattleView, Hex};
use crate::game::{Event, MatchView, Pos};
use serde::{Deserialize, Serialize};

/// Wire envelope: every message is `{ "protocol": 1, "type": "ping", ... }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Envelope {
    pub protocol: u8,
    #[serde(flatten)]
    pub payload: Payload,
}

/// Messages both ends exchange, internally tagged as `{ protocol, type, ... }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Payload {
    Ping,
    Pong,
    /// Creator request: opens a match with a per-turn timer in seconds.
    Create {
        turn_seconds: u16,
        /// M4: the second seat is a bot player (nobody joins it).
        #[serde(default)]
        bot: bool,
    },
    /// Answer to the creator (player 1), right away.
    Created {
        match_id: String,
        player: u8,
        view: MatchView,
    },
    /// Second player request for an open match.
    Join {
        match_id: String,
    },
    Joined {
        match_id: String,
        player: u8,
        view: MatchView,
    },
    /// Player intent: move this player's single hero to a destination tile.
    Move {
        dest: Pos,
        /// M27-T3: which hero walks; absent means the seat's first (older clients).
        #[serde(default)]
        hero: Option<String>,
    },
    /// Player intent: end the current turn.
    EndTurn,
    /// M17-T2: answer a pending level-up with one of its two options.
    LevelUp {
        pick: u8,
    },
    /// M2: the tactical battle for this match (None when no battle is running).
    BattleMove {
        dest: Hex,
    },
    BattleStrike {
        target: Hex,
    },
    BattleShoot {
        target: Hex,
    },
    BattleWait,
    BattleDefend,
    /// M3: quick resolve the rest of the battle with the greedy bot.
    BattleAuto,
    /// M32-T1: leave the field — the other side wins, the hero survives with no
    /// army and walks home to the seat's nearest town.
    Retreat,
    /// M12: the hero casts a spell at a hex (once per round, from its mana).
    BattleSpell {
        spell: String,
        target: Hex,
    },
    /// M3: build a town building (catalog names, e.g. "barracks").
    Build {
        building: String,
    },
    /// M20-T2: answer a found chest — 0 takes the scrap, 1 the experience.
    Chest {
        pick: u8,
    },
    /// M25-T1: answer an arena — 0 sharpens attack, 1 defense.
    Arena {
        pick: u8,
    },
    /// M30-T3: buy a war machine at the smith.
    BuyMachine {
        kind: String,
    },
    /// M25-T2: buy creatures at a dwelling the hero stands on.
    RecruitAt {
        pos: Pos,
        count: u16,
    },
    /// M19-T4: cast a spell on the ADVENTURE map (name from the book; `target`
    /// is the aimed tile, absent for spells that need none).
    Adventure {
        spell: String,
        #[serde(default)]
        target: Option<Pos>,
    },
    /// M21-T1: the forge turns a hero stack into its upgraded kind.
    Upgrade {
        unit: String,
        count: u16,
    },
    /// M3: recruit units into the town garrison.
    Recruit {
        unit: String,
        count: u16,
    },
    /// M11-T2: move units between the hero army and the own town garrison
    /// (`to_garrison` picks the direction); the hero must stand in the town.
    GarrisonTransfer {
        to_garrison: bool,
        unit: String,
        count: u16,
    },
    /// M15-T3: hire a hero in the own town after losing the last one.
    HireHero,
    /// State push after create/join/intents/timer expiry, with the events that
    /// caused it. Battle startup is NOT a separate message: when a walk reaches a
    /// defender, the next Snapshot carries `battle` = Some(...) (issue #13).
    Snapshot {
        view: MatchView,
        #[serde(default)]
        battle: Option<BattleView>,
        #[serde(default)]
        events: Vec<Event>,
    },
    /// Rejects (wrong sender, unknown match, game over...).
    Error {
        reason: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{MatchView, Pos};
    #[test]
    fn ping_envelope_roundtrip() {
        let json = r#"{"protocol":1,"type":"ping"}"#;
        let env: Envelope = serde_json::from_str(json).unwrap();
        assert_eq!(
            env,
            Envelope {
                protocol: 1,
                payload: Payload::Ping
            }
        );
        assert_eq!(serde_json::to_string(&env).unwrap(), json);
    }

    #[test]
    fn match_protocol_roundtrip() {
        let view = MatchView::test_fixture(0, 30, 1);
        let out = serde_json::to_string(&Envelope {
            protocol: 1,
            payload: Payload::Created {
                match_id: "m1".into(),
                player: 1,
                view: view.clone(),
            },
        })
        .unwrap();
        let env: Envelope = serde_json::from_str(&out).unwrap();
        match env.payload {
            Payload::Created {
                match_id,
                player,
                view: v,
            } => {
                assert_eq!((match_id.as_str(), player), ("m1", 1));
                assert_eq!(v, view);
            }
            other => panic!("wrong payload: {other:?}"),
        }
        let intent = serde_json::to_string(&Envelope {
            protocol: 1,
            payload: Payload::Move {
                dest: Pos { x: 1, y: 0 },
                hero: None,
            },
        })
        .unwrap();
        let env: Envelope = serde_json::from_str(&intent).unwrap();
        assert_eq!(
            env.payload,
            Payload::Move {
                dest: Pos { x: 1, y: 0 },
                hero: None,
            }
        );
    }

    #[test]
    fn malformed_envelopes_are_rejected() {
        // Junk the transport would answer with its catch-all error: parse
        // failure, wrong protocol type, and an unknown payload tag.
        assert!(serde_json::from_str::<Envelope>("not json").is_err());
        assert!(serde_json::from_str::<Envelope>(r#"{"protocol":"1","type":"ping"}"#).is_err());
        assert!(serde_json::from_str::<Envelope>(r#"{"protocol":1,"type":"nonsense"}"#).is_err());
    }
}
