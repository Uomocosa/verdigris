use crate::THIS;
use crate::card_text;
use crate::logic;
use crate::terms;

/// 702.20a
///
/// Vigilance is a static ability that modifies the rules for the declare attackers step.
#[must_use]
pub fn r702_20a_vigilance() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.20/vigilance");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![THIS.doesnt(card_text::tap()).when_caused_by(card_text::attack())]
}
