use serde::{Deserialize, Serialize};

use crate::{GameFormat, MoveKind};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NumberedMove {
    pub number: u32,
    pub text: String,
    pub card: Option<u64>,
    pub kind: MoveKind,
    pub target_player: Option<u32>,
    pub target_stack: Option<u64>,
    pub damage_source: Option<u64>,
    pub damage_receiver_card: Option<u64>,
    pub damage_receiver_player: Option<u32>,
    pub damage_total: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitingGame {
    pub code: String,
    pub format: GameFormat,
}
