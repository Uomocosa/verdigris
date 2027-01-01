pub mod card_images;
mod constants;
mod engine_host;
mod magic_match;
mod messages;
#[path = "../mtds/mod.rs"]
mod mtds;
mod snapshot;
pub mod web;

pub use card_images::{
    CardDownloadOutcome, CardImageDownloader, CardImageManifest, FetchedCardImage, ImageFetchError,
    ManifestEntry, PrintedCard, ScryfallImageSource, Sleeper,
};
pub use constants::{BEARS_IN_HAND, BEARS_IN_LIBRARY, FORESTS_IN_HAND, FORESTS_IN_LIBRARY};
pub use engine_host::EngineHost;
pub use magic_match::MagicMatch;
pub use magic_match::MatchError;
pub use messages::{
    CardView, ClientMessage, GameFormat, ManaCostSymbol, ManaPoolView, MoveKind, NumberedMove,
    OpenQuestion, PlayerView, ServerMessage, StackItemView, StackTargetView, View, WaitingGame,
};
pub use snapshot::{
    BoardSnapshot, CardSnapshot, CardVisibility, CounterSnapshot, PlayerSnapshot, StackSnapshot,
    StackTarget,
};
pub use web::{
    Command, ConnState, CreatedGame, EventSender, FunnelOutcome, FunnelStart, Game, GameEvent,
    GameEventKind, GameThread, Lobby, LobbyInner, Outbox, PageResponse, PreparedGame, Seat, Server,
    Tailscale, WebResponse, WebSocketConnection,
};

#[cfg(test)]
pub(crate) use web::{
    make_game, receive_message, receive_view_message, send_client, start_test_server,
};
