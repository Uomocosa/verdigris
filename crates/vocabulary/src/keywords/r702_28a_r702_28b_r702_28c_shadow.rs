use crate::THIS;
use crate::events;
use crate::logic;
use crate::terms;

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
pub fn r702_28a_r702_28b_r702_28c_shadow() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.28/shadow");
pub const CANT_BE_BLOCKED_WITHOUT_SHADOW: logic::RestrictionId =
    logic::RestrictionId::rule("702.28b/blockers");
pub const CANT_BLOCK_WITHOUT_SHADOW: logic::RestrictionId =
    logic::RestrictionId::rule("702.28b/attackers");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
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
    use crate::events;
    use crate::terms;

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
                terms::Modification::Rule(terms::RuleChange {
                    target: terms::Target::event::<events::DeclareBlocker>(),
                    change: terms::Change::Restrict {
                        holder: events::DeclareBlocker::ATTACKER.into(),
                        restriction: super::CANT_BE_BLOCKED_WITHOUT_SHADOW
                            .restriction(!(!events::DeclareBlocker::BLOCKER.has(super::ID))),
                    },
                }),
                terms::Modification::Rule(terms::RuleChange {
                    target: terms::Target::event::<events::DeclareBlocker>(),
                    change: terms::Change::Restrict {
                        holder: events::DeclareBlocker::BLOCKER.into(),
                        restriction: super::CANT_BLOCK_WITHOUT_SHADOW
                            .restriction(!(!events::DeclareBlocker::ATTACKER.has(super::ID))),
                    },
                }),
            ]
        );
    }
}
