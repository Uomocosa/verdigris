use crate::THIS;
use crate::effects;
use crate::events;
use crate::keywords;
use crate::rules;

/// 702.18a Shroud is a static ability. “Shroud” means “This permanent or player can’t be the
/// target of spells or abilities.”
///
/// 702.18b Multiple instances of shroud on the same permanent or player are redundant.
#[must_use]
pub fn r702_18a_r702_18b_shroud() -> keywords::Keyword {
    keywords::Keyword::from_plain(ID, abilities)
}

pub const ID: keywords::KeywordId = keywords::KeywordId("702.18/shroud");
pub const CANT_BE_TARGETED: rules::RestrictionId = rules::RestrictionId::rule("702.18a/shroud");

fn abilities() -> Vec<effects::Modification> {
    vec![
        THIS.as_::<events::BecomeTarget>(events::BecomeTarget::TARGET)
            .forbid(rules::always())
            .citing(CANT_BE_TARGETED),
    ]
}

#[cfg(test)]
mod tests {
    use crate::effects;
    use crate::events;
    use crate::events::BecomeTarget;
    use crate::legality::prelude::*;
    use crate::rules;
    use vocabulary::rules::traits::event::Event;

    use super::CANT_BE_TARGETED;
    use super::ID;

    const SHROUD: &str = "702.18/shroud";

    #[test]
    fn test_usage() {
        assert_eq!(super::r702_18a_r702_18b_shroud().id, ID);
        assert_eq!(
            super::r702_18a_r702_18b_shroud().abilities(),
            super::abilities()
        );
        assert_eq!(
            super::abilities(),
            vec![effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::event::<events::BecomeTarget>(),
                change: rules::Change::Restrict {
                    holder: events::BecomeTarget::TARGET.into(),
                    restriction: CANT_BE_TARGETED.restriction(!rules::Condition::True),
                },
            })]
        );
    }

    #[test]
    fn translation_matches_the_rule() {
        let datalog_rules = rules![
            violates(BecomeTarget::ID, C, P, CANT_BE_TARGETED)
                <- candidate(BecomeTarget::ID, C, P), has_keyword(C, SHROUD),
                   !waived(BecomeTarget::ID, C, P, CANT_BE_TARGETED)
        ];
        assert_datalog!(keyword: ID, super::abilities(), datalog_rules);
    }
}
