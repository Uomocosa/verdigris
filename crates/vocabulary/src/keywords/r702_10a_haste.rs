use crate::THIS;
use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

/// 702.10a
///
/// Haste is a static ability.
#[must_use]
pub fn r702_10a_haste() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.10/haste");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![THIS.ignores(events::attack::SUMMONING_SICK).when(&card_text::attack())]
}
