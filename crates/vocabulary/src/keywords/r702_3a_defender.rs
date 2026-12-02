use crate::THIS;
use crate::card_text;
use crate::logic;
use crate::terms;

/// 702.3a
///
/// Defender is a static ability.
#[must_use]
pub fn r702_3a_defender() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.3/defender");
pub const CANT_ATTACK: logic::RestrictionId = logic::RestrictionId::rule("702.3b/defender");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![THIS.cant(card_text::attack()).per(CANT_ATTACK)]
}
