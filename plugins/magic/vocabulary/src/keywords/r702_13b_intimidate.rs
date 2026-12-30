use crate::prelude::*;

/// 702.13b
///
/// A creature with intimidate can’t be blocked except by artifact creatures and/or creatures that
/// share a color with it. (See rule 509, “Declare Blockers Step.”)
///
/// # Restates
///
/// 702.13a Intimidate is an evasion ability.
///
/// 702.13c Multiple instances of intimidate on the same creature are redundant.
#[keyword("702.13/intimidate", redundant)]
pub fn intimidate() -> logic::Keyword {
    THIS.cant_be(blocked())
        .except_by(creature() & (artifact() | sharing_a(COLOR).with(THIS)))
        .per(BLOCKERS)
}

pub const BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("702.13b/blockers");
