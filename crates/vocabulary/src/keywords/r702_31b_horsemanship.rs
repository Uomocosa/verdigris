use crate::prelude::*;

/// 702.31b
///
/// A creature with horsemanship can’t be blocked by creatures without horsemanship. A creature
/// with horsemanship can block a creature with or without horsemanship. (See rule 509, “Declare
/// Blockers Step.”)
#[keyword("702.31/horsemanship", redundant)]
pub fn horsemanship() -> logic::Keyword {
    THIS.cant_be(blocked()).except_by(creature() & with(horsemanship())).per(BLOCKERS)
}

pub const BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("702.31b/blockers");
