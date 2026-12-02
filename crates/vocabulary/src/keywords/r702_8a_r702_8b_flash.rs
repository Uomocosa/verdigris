use crate::THIS;
use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

/// 702.8a
///
/// Flash is a static ability that functions in any zone from which you could play the card it’s on.
/// “Flash” means “You may play this card any time you could cast an instant.”
///
/// 702.8b
///
/// Multiple instances of flash on the same object are redundant.
#[must_use]
pub fn flash() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.8/flash");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![THIS.ignores(events::cast::SORCERY_TIMING).when(&card_text::casting())]
}
