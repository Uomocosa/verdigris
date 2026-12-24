use crate::cost;
use crate::prelude::*;

/// 702.125a
///
/// Undaunted is a static ability that functions while the spell with undaunted is on the stack.
/// Undaunted means “This spell costs {1} less to cast for each opponent you have.”
///
/// # Restates
///
/// 702.125b Players who have left the game are not counted when determining how many opponents
/// you have.
///
/// 702.125c If a spell has multiple instances of undaunted, each of them applies.
#[keyword("702.125a/undaunted")]
pub fn undaunted() -> logic::Keyword {
    THIS.costs_less(cost![1] * count(OPPONENT))
}
