use crate::players;
use magic_vocabulary::logic;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HappenedRow {
    pub turn: u32,
    pub seq: u32,
    pub event: &'static str,
    pub arg: &'static str,
    pub value: frogmyr::Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WasRow {
    pub seq: u32,
    pub entity: u64,
    pub characteristic: &'static str,
    pub value: frogmyr::Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepStart {
    pub step: logic::Step,
    pub active: players::PlayerId,
    pub turn: u32,
    pub seq: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Now {
    pub you: Option<players::PlayerId>,
    pub active: Option<players::PlayerId>,
    pub step: Option<logic::Step>,
    pub turn: u32,
}
