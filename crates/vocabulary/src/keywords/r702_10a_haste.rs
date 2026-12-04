use crate::prelude::*;

/// 702.10a
///
/// Haste is a static ability.
#[must_use]
pub fn haste() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.10/haste");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    modifications![THIS.ignores(events::attack::SUMMONING_SICK).when(&attack())]
}
