use crate::THIS;
use crate::cards;
use crate::effects;
use crate::events;
use crate::keywords;
use crate::rules;

/// 702.11b “Hexproof” on a permanent means “This permanent can’t be the target of spells or
/// abilities your opponents control.”
#[must_use]
pub fn r702_11b_hexproof() -> keywords::Keyword {
    keywords::Keyword::from_plain(ID, abilities)
}

pub const ID: keywords::KeywordId = keywords::KeywordId("702.11/hexproof");
pub const CANT_BE_TARGETED: rules::RestrictionId = rules::RestrictionId::rule("702.11b/hexproof");

fn abilities() -> Vec<effects::Modification> {
    vec![
        THIS.as_::<events::BecomeTarget>(events::BecomeTarget::TARGET)
            .forbid(
                !(rules::points_to::<cards::Controller>(
                    events::BecomeTarget::SPELL_OR_ABILITY.controller(),
                ) | rules::is(events::BecomeTarget::SPELL_OR_ABILITY.controller()))
                .of(events::BecomeTarget::TARGET),
            )
            .citing(CANT_BE_TARGETED),
    ]
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::effects;
    use crate::events;
    use crate::events::BecomeTarget;
    use crate::legality::prelude::*;
    use crate::rules;
    use vocabulary::rules::traits::event::Event;

    use super::CANT_BE_TARGETED;
    use super::ID;

    const HEXPROOF: &str = "702.11/hexproof";

    #[test]
    fn test_usage() {
        assert_eq!(super::r702_11b_hexproof().id, ID);
        assert_eq!(super::r702_11b_hexproof().abilities(), super::abilities());
        assert_eq!(
            super::abilities(),
            vec![effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::event::<events::BecomeTarget>(),
                change: rules::Change::Restrict {
                    holder: events::BecomeTarget::TARGET.into(),
                    restriction: CANT_BE_TARGETED.restriction(
                        !(!(rules::points_to::<cards::Controller>(
                            events::BecomeTarget::SPELL_OR_ABILITY.controller()
                        ) | rules::is(events::BecomeTarget::SPELL_OR_ABILITY.controller()))
                        .of(events::BecomeTarget::TARGET))
                    ),
                },
            })]
        );
    }

    #[test]
    fn translation_matches_the_rule() {
        let datalog_rules = rules![
            violates(BecomeTarget::ID, C, P, CANT_BE_TARGETED)
                <- candidate(BecomeTarget::ID, C, P), has_keyword(C, HEXPROOF),
                   !holds_0(C, P),
                   !waived(BecomeTarget::ID, C, P, CANT_BE_TARGETED);
            holds_0(C, P) <- holds_1(C, P);
            holds_1(C, P) <- controller(C, W), controller(P, W);
            holds_0(C, P) <- holds_2(C, P);
            holds_2(C, P) <- controller(P, C)
        ];
        assert_datalog!(keyword: ID, super::abilities(), datalog_rules);
    }
}
