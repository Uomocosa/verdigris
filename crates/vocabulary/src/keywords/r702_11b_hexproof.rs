use crate::THIS;
use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

/// 702.11b
///
/// “Hexproof” on a permanent means “This permanent can’t be the target of spells or abilities your
/// opponents control.”
#[must_use]
pub fn r702_11b_hexproof() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.11/hexproof");
pub const CANT_BE_TARGETED: logic::RestrictionId = logic::RestrictionId::rule("702.11b/hexproof");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![
        THIS.as_::<events::BecomeTarget>(events::BecomeTarget::TARGET)
            .forbid(
                !(card_text::points_to::<terms::Controller>(
                    events::BecomeTarget::SPELL_OR_ABILITY.controller(),
                ) | card_text::is(events::BecomeTarget::SPELL_OR_ABILITY.controller()))
                .of(events::BecomeTarget::TARGET),
            )
            .citing(CANT_BE_TARGETED),
    ]
}
