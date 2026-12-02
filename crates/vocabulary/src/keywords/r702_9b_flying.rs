use crate::THIS;
use crate::card_text;
use crate::keywords;
use crate::logic;
use crate::terms;

/// 702.9b
///
/// A creature with flying can’t be blocked except by creatures with flying and/or reach. A creature
/// with flying can block a creature with or without flying. (See rule 509, “Declare Blockers Step,”
/// and rule 702.17, “Reach.”)
#[must_use]
pub fn flying() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.9/flying");
pub const BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("702.9b/blockers");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![
        THIS.cant_be(card_text::blocked())
            .except_by(
                card_text::creature()
                    & (card_text::with(flying()) | card_text::with(keywords::reach())),
            )
            .per(BLOCKERS),
    ]
}
