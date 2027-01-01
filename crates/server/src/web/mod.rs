#[path = "__basic__/mod.rs"]
mod basic;
pub mod constants;
mod game_thread;
mod lobby;
mod server;
mod tailscale;

pub use basic::{
    Command, ConnState, CreatedGame, EventSender, FunnelOutcome, FunnelStart, Game, GameEvent,
    GameEventKind, LobbyInner, Outbox, PageResponse, PreparedGame, Seat, WebResponse,
    WebSocketConnection,
};
pub use game_thread::GameThread;
pub use lobby::Lobby;
pub use server::Server;
pub use tailscale::Tailscale;

#[cfg(test)]
pub(crate) use basic::{
    make_game, receive_message, receive_view_message, send_client, start_test_server,
};
