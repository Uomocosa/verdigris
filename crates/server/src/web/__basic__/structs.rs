use crate::{GameEventKind, GameFormat, GameThread, Outbox};

pub struct GameEvent {
    pub code: String,
    pub kind: GameEventKind,
}

pub struct Seat {
    pub token: String,
    pub deck: Option<String>,
    pub outbox: Option<Outbox>,
    pub connection_id: u64,
    pub has_asked_new_game: bool,
}

pub struct Game {
    pub format: GameFormat,
    pub seats: Vec<Seat>,
    pub is_started: bool,
    pub is_over: bool,
    pub thread: GameThread,
    pub empty_since_millis: Option<u64>,
    pub prepared: Option<PreparedGame>,
}

#[derive(Clone)]
pub struct PreparedGame {
    pub turn_number: u32,
    pub step: verdigris_rule_engine::turns::Step,
    pub setups: [verdigris_rule_engine::testing::PlayerSetup; 2],
}

#[derive(Default)]
pub struct LobbyInner {
    pub games: std::collections::HashMap<String, Game>,
    pub version: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreatedGame {
    pub code: String,
    pub seat: u32,
    pub token: String,
    pub is_started: bool,
}

pub struct PageResponse {
    pub status: u16,
    pub content_type: String,
    pub etag: String,
    pub body: Vec<u8>,
    pub is_gzip_encoded: bool,
}

pub struct FunnelStart {
    pub name: String,
    pub child: std::process::Child,
    pub output: std::sync::Arc<std::sync::Mutex<String>>,
}

pub struct ConnState {
    pub code: Option<String>,
    pub seat: u32,
    pub connection_id: u64,
}
