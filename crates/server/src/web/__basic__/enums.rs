use crate::{GameFormat, View};

pub enum Command {
    Start {
        format: GameFormat,
        decks: Vec<String>,
        seed: u64,
    },
    Take {
        seat: u32,
        revision: u64,
        moves: Vec<u32>,
        amounts: Vec<u32>,
    },
    Refresh {
        seat: u32,
    },
    SetAutoPass {
        seat: u32,
        is_auto_pass_enabled: bool,
    },
    Restart {
        seed: u64,
    },
    Shutdown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FunnelOutcome {
    Working,
    Failed(String),
    Pending,
}

pub enum GameEventKind {
    Views(Vec<(u32, View)>),
    RefusedTo { seat: u32, text: String },
    Crashed { text: String },
    Failed { text: String },
}
