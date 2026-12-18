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
            if let Ok(events) = lm.game.apply(Intent::EndTurn) {
                lm.deadline = Instant::now() + Duration::from_secs(lm.turn_seconds.max(1) as u64);
                broadcast(lm, events);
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
            Payload::Create { turn_seconds } => {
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
                };
                lm.game.seed_standard();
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
                    .filter(|lm| lm.game.winner.is_none() && !lm.conns.contains_key(&2))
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
            Payload::Move { dest } => match &me {
                Some((match_id, my_player)) => {
                    if let Some(reply) =
                        handle_intent(&registry, match_id, *my_player, Payload::Move { dest })
                    {
                        send(&tx, reply);
                    }
                }
                None => send(&tx, error("create or join a match first")),
            },
            Payload::EndTurn => match &me {
                Some((match_id, my_player)) => {
                    if let Some(reply) =
                        handle_intent(&registry, match_id, *my_player, Payload::EndTurn)
                    {
                        send(&tx, reply);
                    }
                }
                None => send(&tx, error("create or join a match first")),
            },
            _ => send(&tx, error("unsupported message")),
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
    // Close the race between the deadline and the next sweeper pass.
    if lm.game.winner.is_none() && Instant::now() >= lm.deadline {
        if let Ok(events) = lm.game.apply(Intent::EndTurn) {
            lm.deadline = Instant::now() + Duration::from_secs(lm.turn_seconds.max(1) as u64);
            broadcast(lm, events);
        }
    }
    if lm.game.current_player() != my_player {
        return Some(error("not your turn"));
    }
    let intent = if let Payload::Move { dest } = payload {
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
    let is_end_turn = matches!(intent, Intent::EndTurn);
    match lm.game.apply(intent) {
        Ok(events) => {
            // A fresh clock belongs to the turn's owner: only starting a new turn
            // re-arms the deadline; moving within a turn must not extend it.
            if is_end_turn {
                lm.deadline = Instant::now() + Duration::from_secs(lm.turn_seconds.max(1) as u64);
            }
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
