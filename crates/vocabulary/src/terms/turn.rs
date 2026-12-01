use crate::logic;
use crate::players;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Turn {
    pub number: u32,
    pub active: players::PlayerId,
    pub step: logic::Step,
}
