use crate::THIS;
use crate::card_text;
use crate::logic;
use crate::terms;

/// 702.36b
///
/// A creature with fear can’t be blocked except by artifact creatures and/or black creatures. (See
/// rule 509, “Declare Blockers Step.”)
#[must_use]
pub fn r702_36b_fear() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.36/fear");
pub const BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("702.36b/blockers");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![
        THIS.cant_be(card_text::blocked())
            .except_by(card_text::creature() & (card_text::artifact() | card_text::black()))
            .per(BLOCKERS),
    ]
}
