use crate::THIS;
use crate::effects;
use crate::events;
use crate::keywords;
use crate::rules;

/// 702.28a Shadow is an evasion ability.
///
/// 702.28b A creature with shadow can’t be blocked by creatures without shadow, and a creature
/// without shadow can’t be blocked by creatures with shadow. (See rule 509, “Declare Blockers
/// Step.”)
///
/// 702.28c Multiple instances of shadow on the same creature are redundant.
#[must_use]
pub fn r702_28a_r702_28b_r702_28c_shadow() -> keywords::Keyword {
    keywords::Keyword::from_plain(ID, abilities)
}

pub const ID: keywords::KeywordId = keywords::KeywordId("702.28/shadow");
pub const CANT_BE_BLOCKED_WITHOUT_SHADOW: rules::RestrictionId =
    rules::RestrictionId::rule("702.28b/blockers");
pub const CANT_BLOCK_WITHOUT_SHADOW: rules::RestrictionId =
    rules::RestrictionId::rule("702.28b/attackers");

fn abilities() -> Vec<effects::Modification> {
    vec![
        THIS.as_::<events::DeclareBlocker>(events::DeclareBlocker::ATTACKER)
            .forbid(!events::DeclareBlocker::BLOCKER.has(ID))
            .citing(CANT_BE_BLOCKED_WITHOUT_SHADOW),
        THIS.as_::<events::DeclareBlocker>(events::DeclareBlocker::BLOCKER)
            .forbid(!events::DeclareBlocker::ATTACKER.has(ID))
            .citing(CANT_BLOCK_WITHOUT_SHADOW),
    ]
}

#[cfg(test)]
mod tests {
    use crate::effects;
    use crate::events;
    use crate::legality::prelude::*;
    use crate::rules;
    use vocabulary::rules::traits::event::Event;

    use super::CANT_BE_BLOCKED_WITHOUT_SHADOW;
    use super::CANT_BLOCK_WITHOUT_SHADOW;
    use super::ID;

    const SHADOW: &str = "702.28/shadow";

    #[test]
    fn test_usage() {
        assert_eq!(super::r702_28a_r702_28b_r702_28c_shadow().id, ID);
        assert_eq!(
            super::r702_28a_r702_28b_r702_28c_shadow().abilities(),
            super::abilities()
        );
        assert_eq!(
            super::abilities(),
            vec![
                effects::Modification::Rule(rules::RuleChange {
                    target: rules::Target::event::<events::DeclareBlocker>(),
                    change: rules::Change::Restrict {
                        holder: events::DeclareBlocker::ATTACKER.into(),
                        restriction: CANT_BE_BLOCKED_WITHOUT_SHADOW
                            .restriction(!(!events::DeclareBlocker::BLOCKER.has(ID))),
                    },
                }),
                effects::Modification::Rule(rules::RuleChange {
                    target: rules::Target::event::<events::DeclareBlocker>(),
                    change: rules::Change::Restrict {
                        holder: events::DeclareBlocker::BLOCKER.into(),
                        restriction: CANT_BLOCK_WITHOUT_SHADOW
                            .restriction(!(!events::DeclareBlocker::ATTACKER.has(ID))),
                    },
                }),
            ]
        );
    }

    #[test]
    fn translation_matches_the_rule() {
        let datalog_rules = rules![
            violates(DeclareBlocker::ID, C, P, CANT_BE_BLOCKED_WITHOUT_SHADOW)
                <- candidate(DeclareBlocker::ID, C, P), has_keyword(P, SHADOW),
                   !has_keyword(C, SHADOW),
                   !waived(DeclareBlocker::ID, C, P, CANT_BE_BLOCKED_WITHOUT_SHADOW);
            violates(DeclareBlocker::ID, C, P, CANT_BLOCK_WITHOUT_SHADOW)
                <- candidate(DeclareBlocker::ID, C, P), has_keyword(C, SHADOW),
                   !has_keyword(P, SHADOW),
                   !waived(DeclareBlocker::ID, C, P, CANT_BLOCK_WITHOUT_SHADOW)
        ];
        assert_datalog!(keyword: ID, super::abilities(), datalog_rules);
    }
}
