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
    game::{Event, Intent, Match},
    Envelope, Payload,
};
use tokio::sync::mpsc;

type Registry = Arc<Mutex<HashMap<String, LiveMatch>>>;

struct LiveMatch {
    id: String,
    game: Match,
    turn_seconds: u16,
    deadline: Instant,
    // shortcut: matches are never pruned; persistence/pruning lands in M3+
    conns: HashMap<u8, mpsc::UnboundedSender<Message>>,
}

pub fn build_router() -> Router {
    let registry: Registry = Arc::default();
    tokio::spawn(sweeper(registry.clone()));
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
            .filter(|(_, lm)| lm.game.winner.is_none() && Instant::now() >= lm.deadline)
            .map(|(id, _)| id.clone())
            .collect();
        for id in due {
            let lm = matches.get_mut(&id).unwrap();
            if lm.game.apply(Intent::EndTurn).is_ok() {
                lm.deadline = Instant::now() + Duration::from_secs(lm.turn_seconds as u64);
                broadcast(lm, vec![]);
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

/// Pushes a personalized snapshot with `events` to every connected player.
fn broadcast(lm: &mut LiveMatch, events: Vec<Event>) {
    let id = lm.id.clone();
    for (player, tx) in &lm.conns {
        let view = lm.game.view_for(&id, lm.turn_seconds, *player);
        send(
            tx,
            envelope(Payload::Snapshot {
                view,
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

    // Handshake: the first message decides Create or Join (plain Ping still allowed before that).
    let first = match stream.next().await {
        Some(Ok(Message::Text(text))) => text.to_string(),
        _ => return,
    };
    if let Ok(env) = serde_json::from_str::<Envelope>(&first) {
        if env.payload == Payload::Ping {
            send(&tx, envelope(Payload::Pong));
            return;
        }
    }
    let (match_id, my_player) = match serde_json::from_str::<Envelope>(&first).map(|e| e.payload) {
        Ok(Payload::Create { turn_seconds }) => {
            let id = uuid::Uuid::new_v4().to_string();
            let mut lm = LiveMatch {
                id: id.clone(),
                game: Match::new_two_players(),
                turn_seconds,
                deadline: Instant::now() + Duration::from_secs(turn_seconds.max(1) as u64),
                conns: HashMap::from([(1, tx.clone())]),
            };
            let view = lm.game.view_for(&id, turn_seconds, 1);
            send(
                &tx,
                envelope(Payload::Created {
                    match_id: id.clone(),
                    player: 1,
                    view,
                }),
            );
            registry.lock().unwrap().insert(id.clone(), lm);
            (id, 1u8)
        }
        Ok(Payload::Join { match_id }) => {
            let mut matches = registry.lock().unwrap();
            let mut player = 0u8;
            let mut reply = None;
            if let Some(lm) = matches.get_mut(&match_id) {
                if lm.game.winner.is_none() && lm.conns.len() < 2 && !lm.conns.contains_key(&2) {
                    lm.conns.insert(2, tx.clone());
                    let view = lm.game.view_for(&match_id, lm.turn_seconds, 2);
                    player = 2;
                    reply = Some(envelope(Payload::Joined {
                        match_id: match_id.clone(),
                        player: 2,
                        view,
                    }));
                }
            }
            if player == 0 {
                send(&tx, error("unknown or full match"));
                return;
            }
            send(&tx, reply.unwrap());
            if let Some(lm) = matches.get_mut(&match_id) {
                broadcast(lm, vec![]);
            }
            (match_id, player)
        }
        _ => {
            send(&tx, error("first message must be create or join"));
            return;
        }
    };

    // Reader loop: intents from this player.
    while let Some(Ok(Message::Text(text))) = stream.next().await {
        if let Some(reply) = handle_text(&registry, &match_id, my_player, &text) {
            send(&tx, reply);
        }
    }
    // Client gone: release the seat.
    if let Some(lm) = registry.lock().unwrap().get_mut(&match_id) {
        lm.conns.remove(&my_player);
    }
}

fn handle_text(registry: &Registry, match_id: &str, my_player: u8, text: &str) -> Option<Envelope> {
    let env = serde_json::from_str::<Envelope>(text).ok()?;
    match env.payload {
        Payload::Ping => return Some(envelope(Payload::Pong)),
        Payload::Move { .. } | Payload::EndTurn => {}
        _ => return Some(error("unsupported message")),
    }
    let mut matches = registry.lock().unwrap();
    let lm = matches.get_mut(match_id)?;
    if lm.game.current_player() != my_player {
        return Some(error("not your turn"));
    }
    let intent = if let Payload::Move { dest } = env.payload {
        let hero = lm
            .game
            .players
            .iter()
            .find(|p| p.id == my_player)
            .and_then(|p| p.hero.as_ref())
            .map(|h| h.name.clone());
        match hero {
            Some(hero) => Intent::Move { hero, dest },
            None => return Some(error("you have no hero left")),
        }
    } else {
        Intent::EndTurn
    };
    match lm.game.apply(intent) {
        Ok(events) => {
            lm.deadline = Instant::now() + Duration::from_secs(lm.turn_seconds as u64);
            broadcast(lm, events);
        }
        Err(reject) => return Some(error(&format!("{reject:?}"))),
    }
    None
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
