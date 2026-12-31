use serde::{Deserialize, Serialize};

use crate::{GameFormat, MoveKind};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NumberedMove {
    pub number: u32,
    pub text: String,
    pub card: Option<u64>,
    pub kind: MoveKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitingGame {
    pub code: String,
    pub format: GameFormat,
}
