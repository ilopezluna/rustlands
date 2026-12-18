//! Transport: HTTP hello and WebSocket endpoint over the pure core.

use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use rustlands_core::{Envelope, Payload};

pub fn build_router() -> Router {
    Router::new()
        .route("/", get(hello))
        .route("/ws", get(ws_upgrade))
}

async fn hello() -> impl IntoResponse {
    concat!("rustlands server ", env!("CARGO_PKG_VERSION"), "\n")
}

async fn ws_upgrade(upgrade: WebSocketUpgrade) -> Response {
    upgrade.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    while let Some(Ok(Message::Text(text))) = socket.recv().await {
        if let Ok(Envelope {
            protocol,
            payload: Payload::Ping,
        }) = serde_json::from_str::<Envelope>(&text)
        {
            let pong = Envelope {
                protocol,
                payload: Payload::Pong,
            };
            if socket
                .send(Message::text(serde_json::to_string(&pong).unwrap()))
                .await
                .is_err()
            {
                break;
            }
        }
    }
}

pub async fn run() -> std::io::Result<()> {
    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    axum::serve(listener, build_router()).await
}
