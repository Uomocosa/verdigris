/// Games the server holds at most.
pub const MAX_GAMES: usize = 20;

/// WebSocket connections the server holds at most.
pub const MAX_CONNECTIONS: usize = 100;

/// The largest message a connection may send, in bytes.
pub const MAX_MESSAGE_BYTES: usize = 65536;

/// Messages one connection may send per second.
pub const MAX_MESSAGES_PER_SECOND: usize = 30;

/// Messages queued for one seat before its connection is dropped.
pub const OUTBOX_CAPACITY: usize = 16;

/// Game events queued for the server before a game thread waits.
pub const EVENT_CAPACITY: usize = 64;

/// A game nobody is connected to is closed after this long, in milliseconds.
pub const IDLE_CLOSE_MILLIS: u64 = 900_000;

/// The port the program listens on.
pub const SERVER_PORT: u16 = 8080;

/// The port `tailscale funnel` publishes.
pub const FUNNEL_HTTPS_PORT: u16 = 8443;

/// Length of the secret in every address.
pub const SECRET_LENGTH: usize = 24;

/// Length of a game code.
pub const CODE_LENGTH: usize = 4;

/// Length of a seat token.
pub const TOKEN_LENGTH: usize = 32;
