//! Pure, deterministic game logic for rustlands. Zero I/O — transport lives in other crates.

pub mod game;

use serde::{Deserialize, Serialize};

/// Wire envelope: every message is `{ "protocol": 1, "type": "ping", ... }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Envelope {
    pub protocol: u8,
    #[serde(flatten)]
    pub payload: Payload,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Payload {
    Ping,
    Pong,
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
