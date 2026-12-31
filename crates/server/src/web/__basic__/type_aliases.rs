use crate::{GameEvent, ServerMessage};

#[cfg(not(target_family = "wasm"))]
pub type Outbox = tokio::sync::mpsc::Sender<ServerMessage>;
#[cfg(target_family = "wasm")]
pub type Outbox = std::sync::mpsc::SyncSender<ServerMessage>;

#[cfg(not(target_family = "wasm"))]
pub type WebSocketConnection = axum::extract::ws::WebSocket;
#[cfg(target_family = "wasm")]
pub type WebSocketConnection = u8;

#[cfg(not(target_family = "wasm"))]
pub type WebResponse = axum::response::Response;
#[cfg(target_family = "wasm")]
pub type WebResponse = u8;

#[cfg(not(target_family = "wasm"))]
pub type EventSender = tokio::sync::mpsc::Sender<GameEvent>;
#[cfg(target_family = "wasm")]
pub type EventSender = std::sync::mpsc::Sender<GameEvent>;
