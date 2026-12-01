use crate::logic;
use crate::terms;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Turn {
    pub number: u32,
    pub active: terms::PlayerId,
    pub step: logic::Step,
}
