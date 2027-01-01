pub mod enums;
pub mod macros;
pub mod structs;
pub mod type_aliases;

pub use enums::{Command, FunnelOutcome, GameEventKind};
pub use structs::{
    ConnState, CreatedGame, FunnelStart, Game, GameEvent, LobbyInner, PageResponse, PreparedGame,
    Seat,
};
pub use type_aliases::{EventSender, Outbox, WebResponse, WebSocketConnection};

#[cfg(test)]
pub(crate) use macros::{
    make_game, receive_message, receive_view_message, send_client, start_test_server,
};
