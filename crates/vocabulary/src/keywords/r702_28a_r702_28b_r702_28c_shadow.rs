use crate::effects;
use crate::events;
use crate::keywords;
use crate::rules;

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
pub fn r702_28a_r702_28b_r702_28c_shadow() -> keywords::Keyword {
    keywords::Keyword::from_plain(ID, abilities)
}

pub const ID: keywords::KeywordId = keywords::KeywordId("702.28/shadow");
pub const CANT_BE_BLOCKED_WITHOUT_SHADOW: rules::RestrictionId =
    rules::RestrictionId::rule("702.28b/blockers");
pub const CANT_BLOCK_WITHOUT_SHADOW: rules::RestrictionId =
    rules::RestrictionId::rule("702.28b/attackers");

fn abilities(_: &keywords::Keyword) -> Vec<effects::Modification> {
    vec![
        effects::Modification::Rule(rules::RuleChange {
            target: rules::Target::event::<events::DeclareBlocker>(),
            change: rules::Change::Restrict {
                holder: events::DeclareBlocker::ATTACKER.into(),
                restriction: CANT_BE_BLOCKED_WITHOUT_SHADOW
                    .restriction(rules::has_keyword(ID).of(events::DeclareBlocker::BLOCKER)),
            },
        }),
        effects::Modification::Rule(rules::RuleChange {
            target: rules::Target::event::<events::DeclareBlocker>(),
            change: rules::Change::Restrict {
                holder: events::DeclareBlocker::BLOCKER.into(),
                restriction: CANT_BLOCK_WITHOUT_SHADOW
                    .restriction(rules::has_keyword(ID).of(events::DeclareBlocker::ATTACKER)),
            },
        }),
    ]
}

#[cfg(test)]
mod tests {
    use crate::effects;
    use crate::events;
    use crate::rules;

    #[test]
    fn test_usage() {
        assert_eq!(super::r702_28a_r702_28b_r702_28c_shadow().id, super::ID);
        assert_eq!(
            super::r702_28a_r702_28b_r702_28c_shadow().abilities(),
            super::abilities(&super::r702_28a_r702_28b_r702_28c_shadow())
        );
        assert_eq!(
            super::abilities(&super::r702_28a_r702_28b_r702_28c_shadow()),
            vec![
                effects::Modification::Rule(rules::RuleChange {
                    target: rules::Target::event::<events::DeclareBlocker>(),
                    change: rules::Change::Restrict {
                        holder: events::DeclareBlocker::ATTACKER.into(),
                        restriction: super::CANT_BE_BLOCKED_WITHOUT_SHADOW.restriction(
                            rules::has_keyword(super::ID).of(events::DeclareBlocker::BLOCKER),
                        ),
                    },
                }),
                effects::Modification::Rule(rules::RuleChange {
                    target: rules::Target::event::<events::DeclareBlocker>(),
                    change: rules::Change::Restrict {
                        holder: events::DeclareBlocker::BLOCKER.into(),
                        restriction: super::CANT_BLOCK_WITHOUT_SHADOW.restriction(
                            rules::has_keyword(super::ID).of(events::DeclareBlocker::ATTACKER),
                        ),
                    },
                }),
            ]
        );
    }
}
