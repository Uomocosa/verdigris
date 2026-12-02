use crate::THIS;
use crate::effects;
use crate::events;
use crate::keywords;
use crate::rules;

/// 702.3a Defender is a static ability.
#[must_use]
pub fn r702_3a_defender() -> keywords::Keyword {
    keywords::Keyword::from_plain(ID, abilities)
}

pub const ID: keywords::KeywordId = keywords::KeywordId("702.3/defender");
pub const CANT_ATTACK: rules::RestrictionId = rules::RestrictionId::rule("702.3b/defender");

fn abilities() -> Vec<effects::Modification> {
    vec![
        THIS.as_::<events::Attack>(events::Attack::ATTACKER)
            .forbid(rules::always())
            .citing(CANT_ATTACK),
    ]
}

#[cfg(test)]
mod tests {
    use crate::effects;
    use crate::events;
    use crate::legality::prelude::*;
    use crate::rules;
    use vocabulary::rules::traits::event::Event;

    use super::CANT_ATTACK;
    use super::ID;

    const DEFENDER: &str = "702.3/defender";

    #[test]
    fn test_usage() {
        assert_eq!(super::r702_3a_defender().id, ID);
        assert_eq!(super::r702_3a_defender().abilities(), super::abilities());
        assert_eq!(
            super::abilities(),
            vec![effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::event::<events::Attack>(),
                change: rules::Change::Restrict {
                    holder: events::Attack::ATTACKER.into(),
                    restriction: CANT_ATTACK.restriction(!rules::Condition::True),
                },
            })]
        );
    }

    #[test]
    fn translation_matches_the_rule() {
        let datalog_rules = rules![
            violates(Attack::ID, C, P, CANT_ATTACK)
                <- candidate(Attack::ID, C, P), has_keyword(C, DEFENDER),
                   !waived(Attack::ID, C, P, CANT_ATTACK)
        ];
        assert_datalog!(keyword: ID, super::abilities(), datalog_rules);
    }
}
