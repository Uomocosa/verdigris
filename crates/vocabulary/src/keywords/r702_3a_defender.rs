use crate::prelude::*;

/// 702.3a
///
/// Defender is a static ability.
#[must_use]
pub fn defender() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.3/defender");
pub const CANT_ATTACK: logic::RestrictionId = logic::RestrictionId::rule("702.3b/defender");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    modifications![THIS.cant(attack()).per(CANT_ATTACK)]
}
