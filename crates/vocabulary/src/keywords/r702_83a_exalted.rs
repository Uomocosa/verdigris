use crate::ATTACKS_ALONE;
use crate::YOU;
use crate::card_text;
use crate::logic;
use crate::pt;
use crate::terms;

/// 702.83a Exalted is a triggered ability. “Exalted” means “Whenever a creature you control attacks
/// alone, that creature gets +1/+1 until end of turn.”
///
/// # Restates
///
/// 702.83b A creature “attacks alone” if it’s the only creature declared as an attacker in a given
/// combat phase. See rule 506.5.
#[must_use]
pub fn exalted() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.83/exalted");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![
        card_text::whenever(
            (card_text::creature() & card_text::controlled_by(YOU)).provided(ATTACKS_ALONE),
            terms::arg_ref::THAT_CREATURE.get(pt!(+1, +1)),
        )
        .into(),
    ]
}
