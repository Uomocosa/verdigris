use serde::{Deserialize, Serialize};

use crate::{GameFormat, View, WaitingGame};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClientMessage {
    ListGames,
    CreateGame {
        format: GameFormat,
        deck: Vec<String>,
    },
    JoinGame {
        code: String,
    },
    Rejoin {
        code: String,
        seat: u32,
        token: String,
    },
    TakeMoves {
        moves: Vec<u32>,
        amounts: Vec<u32>,
    },
    NewGame,
    SetAutoPass {
        enabled: bool,
    },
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
