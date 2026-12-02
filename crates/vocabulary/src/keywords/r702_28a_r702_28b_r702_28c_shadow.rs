use crate::THIS;
use crate::card_text;
use crate::logic;
use crate::terms;

/// 702.28a
///
/// Shadow is an evasion ability.
///
/// 702.28b
///
/// A creature with shadow can’t be blocked by creatures without shadow, and a creature without
/// shadow can’t be blocked by creatures with shadow. (See rule 509, “Declare Blockers Step.”)
///
/// 702.28c
///
/// Multiple instances of shadow on the same creature are redundant.
#[must_use]
pub fn shadow() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.28/shadow");
pub const CANT_BE_BLOCKED_WITHOUT_SHADOW: logic::RestrictionId =
    logic::RestrictionId::rule("702.28b/blockers");
pub const CANT_BLOCK_WITHOUT_SHADOW: logic::RestrictionId =
    logic::RestrictionId::rule("702.28b/attackers");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![
        THIS.cant_be(card_text::blocked())
            .by(card_text::creature() & !card_text::with(shadow()))
            .per(CANT_BE_BLOCKED_WITHOUT_SHADOW),
        THIS.cant(card_text::block())
            .by(card_text::creature() & !card_text::with(shadow()))
            .per(CANT_BLOCK_WITHOUT_SHADOW),
    ]
}
