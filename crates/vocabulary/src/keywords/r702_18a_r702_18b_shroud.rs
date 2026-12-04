use crate::prelude::*;

/// 702.18a
///
/// Shroud is a static ability. “Shroud” means “This permanent or player can’t be the target of
/// spells or abilities.”
///
/// 702.18b
///
/// Multiple instances of shroud on the same permanent or player are redundant.
#[must_use]
pub fn shroud() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.18/shroud");
pub const CANT_BE_TARGETED: logic::RestrictionId = logic::RestrictionId::rule("702.18a/shroud");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    modifications![THIS.cant_be(targeted()).per(CANT_BE_TARGETED)]
}
