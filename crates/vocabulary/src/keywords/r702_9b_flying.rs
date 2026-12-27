use crate::keywords;
use crate::prelude::*;

/// 702.9b
///
/// A creature with flying can’t be blocked except by creatures with flying and/or reach. A creature
/// with flying can block a creature with or without flying. (See rule 509, “Declare Blockers Step,”
/// and rule 702.17, “Reach.”)
#[keyword("702.9/flying", redundant)]
pub fn flying() -> logic::Keyword {
    THIS.cant_be(blocked())
        .except_by(creature() & (with(flying()) | with(keywords::reach())))
        .per(BLOCKERS)
}

pub const BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("702.9b/blockers");
