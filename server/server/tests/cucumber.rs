use std::time::Duration;

use cucumber::{given, then, when, World};
use futures_util::{SinkExt, StreamExt};
use rustlands_core::{Envelope, Payload};
use rustlands_server::build_router;
use tokio_tungstenite::tungstenite::Message;

#[derive(Debug, Default, World)]
pub struct WSWorld {
    addr: Option<String>,
    reply: Option<String>,
}

#[given("a running server")]
async fn running_server(w: &mut WSWorld) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    tokio::spawn(async move { axum::serve(listener, build_router()).await });
    w.addr = Some(addr);
}

#[when("a client sends a ping over WebSocket")]
async fn client_pings(w: &mut WSWorld) {
    let (mut tx, mut rx) =
        tokio_tungstenite::connect_async(format!("ws://{}/ws", w.addr.clone().unwrap()))
            .await
            .unwrap()
            .0
            .split();
    tx.send(Message::text(r#"{"protocol":1,"type":"ping"}"#))
        .await
        .unwrap();
    let reply = tokio::time::timeout(Duration::from_secs(2), rx.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    w.reply = Some(reply.to_text().unwrap().to_string());
}

#[then("the client receives a pong")]
async fn receives_pong(w: &mut WSWorld) {
    let env: Envelope = serde_json::from_str(w.reply.as_ref().unwrap()).unwrap();
    assert_eq!(env.protocol, 1);
    assert_eq!(env.payload, Payload::Pong);
}

#[tokio::main]
async fn main() {
    WSWorld::cucumber()
        .run_and_exit(concat!(env!("CARGO_MANIFEST_DIR"), "/features"))
        .await;
}
