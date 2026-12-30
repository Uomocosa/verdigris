use crate::prelude::*;

/// 702.18a
///
/// Shroud is a static ability. “Shroud” means “This permanent or player can’t be the target of
/// spells or abilities.”
///
/// 702.18b
///
/// Multiple instances of shroud on the same permanent or player are redundant.
#[keyword("702.18/shroud", redundant)]
pub fn shroud() -> logic::Keyword {
    THIS.cant_be(targeted()).per(CANT_BE_TARGETED)
}

pub const CANT_BE_TARGETED: logic::RestrictionId = logic::RestrictionId::rule("702.18a/shroud");
