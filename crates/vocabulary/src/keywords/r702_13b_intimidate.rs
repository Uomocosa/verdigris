use crate::THIS;
use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

/// 702.13b
///
/// A creature with intimidate can’t be blocked except by artifact creatures and/or creatures that
/// share a color with it. (See rule 509, “Declare Blockers Step.”)
///
/// # Restates
///
/// 702.13a Intimidate is an evasion ability.
///
/// 702.13c Multiple instances of intimidate on the same creature are redundant.
#[must_use]
pub fn r702_13b_intimidate() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.13/intimidate");
pub const BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("702.13b/blockers");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![
        THIS.cant_be(card_text::blocked())
            .except_by(
                card_text::creature()
                    & (card_text::artifact()
                        | card_text::sharing_a_color_with(events::DeclareBlocker::ATTACKER)),
            )
            .per(BLOCKERS),
    ]
}
