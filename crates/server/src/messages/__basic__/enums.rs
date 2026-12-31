use serde::{Deserialize, Serialize};

use crate::{GameFormat, View, WaitingGame};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClientMessage {
    ListGames,
    CreateGame {
        format: GameFormat,
        deck: Option<String>,
    },
    JoinGame {
        code: String,
        deck: Option<String>,
    },
    Rejoin {
        code: String,
        seat: u32,
        token: String,
    },
    TakeMoves {
        revision: u64,
        moves: Vec<u32>,
        amounts: Vec<u32>,
    },
    NewGame,
    SetAutoPass {
        enabled: bool,
    },
    LeaveGame,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServerMessage {
    WaitingGames {
        games: Vec<WaitingGame>,
    },
    Joined {
        code: String,
        seat: u32,
        token: String,
    },
    WaitingForOtherPlayer,
    View(Box<View>),
    Refused {
        text: String,
    },
    Closed {
        text: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StackTargetView {
    Card(u64),
    Player(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MoveKind {
    Play,
    Cast,
    Mana,
    Ability,
    Target,
    Attacker,
    Blocker { blocks: Option<u64> },
    Mode,
    Number,
    Damage,
    Pass,
    Concede,
}
