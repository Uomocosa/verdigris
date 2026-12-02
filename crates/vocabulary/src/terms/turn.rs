use crate::logic;
use crate::terms;

/// 500.1.
///
/// A turn consists of five phases, in this order: beginning, precombat main, combat, postcombat
/// main, and ending. Each of these phases takes place every turn, even if nothing happens during
/// the phase. The beginning, combat, and ending phases are further broken down into steps, which
/// proceed in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Turn {
    pub number: u32,
    pub active: terms::PlayerId,
    pub step: logic::Step,
}
