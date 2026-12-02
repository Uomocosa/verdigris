use crate::THIS;
use crate::card_text;
use crate::logic;
use crate::terms;

/// 702.31b
///
/// A creature with horsemanship can’t be blocked by creatures without horsemanship. A creature
/// with horsemanship can block a creature with or without horsemanship. (See rule 509, “Declare
/// Blockers Step.”)
#[must_use]
pub fn horsemanship() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.31/horsemanship");
pub const BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("702.31b/blockers");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![
        THIS.cant_be(card_text::blocked())
            .except_by(card_text::creature() & card_text::with(horsemanship()))
            .per(BLOCKERS),
    ]
}
