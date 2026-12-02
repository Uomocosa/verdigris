use crate::THIS;
use crate::card_text;
use crate::keywords;
use crate::logic;
use crate::terms;

/// 702.17b
///
/// A creature with flying can’t be blocked except by creatures with flying and/or reach. (See rule
/// 509, “Declare Blockers Step,” and rule 702.9, “Flying.”)
///
/// # Reminder text
///
/// "This creature can block creatures with flying."
#[must_use]
pub fn r702_17b_reach() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.17/reach");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![THIS.ignores(keywords::flying::BLOCKERS).when(&card_text::block())]
}
