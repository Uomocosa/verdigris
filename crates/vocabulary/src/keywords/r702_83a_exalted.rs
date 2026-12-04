use crate::prelude::*;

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
        card_text::abilities::whenever_roles(
            card_text::abilities::typed_trigger::TypedTrigger::<events::Attack>::from(
                (creature() & controlled_by(YOU)).provided(ATTACKS_ALONE),
            ),
            |attack| attack.attacker().get(pt!(+1, +1)),
        )
        .into(),
    ]
}
