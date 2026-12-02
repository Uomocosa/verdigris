use crate::THIS;
use crate::card_text;
use crate::logic;
use crate::terms;

/// 702.18a
///
/// Shroud is a static ability. “Shroud” means “This permanent or player can’t be the target of
/// spells or abilities.”
///
/// 702.18b
///
/// Multiple instances of shroud on the same permanent or player are redundant.
#[must_use]
pub fn r702_18a_r702_18b_shroud() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.18/shroud");
pub const CANT_BE_TARGETED: logic::RestrictionId = logic::RestrictionId::rule("702.18a/shroud");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![THIS.cant_be(card_text::targeted()).per(CANT_BE_TARGETED)]
}
