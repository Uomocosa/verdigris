use crate::constants;
use crate::{abilities, turns};

#[must_use]
pub const fn beginning_of(step: turns::Step) -> turns::BeginningOf {
    turns::BeginningOf(step)
}

#[must_use]
pub fn at_end_of_combat() -> abilities::TriggerEvent {
    beginning_of(turns::Step::EndOfCombat).of(constants::PLAYER)
}
