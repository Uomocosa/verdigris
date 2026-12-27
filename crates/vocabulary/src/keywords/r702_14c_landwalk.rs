use crate::prelude::*;

/// 702.14c
///
/// A creature with landwalk can’t be blocked as long as the defending player controls at least one
/// land with the specified land type (as in “islandwalk”), with the specified type or supertype (as
/// in “artifact landwalk”), without the specified type or supertype (as in “nonbasic landwalk”), or
/// with both the specified type or supertype and the specified subtype (as in “snow swampwalk”).
/// (See rule 509, “Declare Blockers Step.”)
#[keyword("702.14/landwalk", redundant)]
pub fn landwalk(land: logic::Filter) -> logic::Keyword {
    THIS.cant_be(blocked()).as_long_as(&DEFENDING_PLAYER.control(land)).per(BLOCKERS)
}

pub const BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("702.14c/blockers");
