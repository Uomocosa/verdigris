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
    vec![terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::event::<events::BecomeTarget>(),
        change: terms::Change::Restrict {
            holder: events::BecomeTarget::TARGET.into(),
            restriction: CANT_BE_TARGETED.restriction(
                (card_text::points_to::<terms::Controller>(
                    events::BecomeTarget::SPELL_OR_ABILITY.controller(),
                ) | card_text::is(events::BecomeTarget::SPELL_OR_ABILITY.controller()))
                .of(events::BecomeTarget::TARGET),
            ),
        },
    })]
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use crate::events;

    #[test]
    fn test_usage() {
        assert_eq!(super::r702_11b_hexproof().id, super::ID);
        assert_eq!(
            super::r702_11b_hexproof().abilities(),
            super::abilities(&super::r702_11b_hexproof())
        );
        assert_eq!(
            super::abilities(&super::r702_11b_hexproof()),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::BecomeTarget>(),
                change: terms::Change::Restrict {
                    holder: events::BecomeTarget::TARGET.into(),
                    restriction: super::CANT_BE_TARGETED.restriction(
                        (card_text::points_to::<terms::Controller>(
                            events::BecomeTarget::SPELL_OR_ABILITY.controller()
                        ) | card_text::is(events::BecomeTarget::SPELL_OR_ABILITY.controller()))
                        .of(events::BecomeTarget::TARGET),
                    ),
                },
            })]
        );
    }
}
