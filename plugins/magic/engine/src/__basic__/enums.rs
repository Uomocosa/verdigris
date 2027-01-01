use magic_vocabulary::logic::Filter;

use crate::basic::structs::{ObjectSnapshot, PlayerSnapshot};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GameQuestion {
    Players,
    All(Filter),
    ActivePlayer,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GameAnswer {
    Players(Vec<PlayerSnapshot>),
    All(Vec<ObjectSnapshot>),
    ActivePlayer(Option<u32>),
}
