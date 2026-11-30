use crate::effects;
use crate::events;
use crate::keywords;
use crate::rules;
use crate::{ASSIGNS_AGAIN, FIRST_COMBAT_DAMAGE_STEP};

/// 702.4b If at least one attacking or blocking creature has first strike (see rule 702.7) or
/// double strike as the combat damage step begins, the only creatures that assign combat damage in
/// that step are those with first strike or double strike. After that step, instead of proceeding
/// to the end of combat step, the phase gets a second combat damage step. The only creatures that
/// assign combat damage in that step are the remaining attackers and blockers that had neither
/// first strike nor double strike as the first combat damage step began, as well as the remaining
/// attackers and blockers that currently have double strike. After that step, the phase proceeds to
/// the end of combat step.
#[doc(hidden)]
#[must_use]
pub fn r702_4b_double_strike() -> keywords::Keyword {
    keywords::Keyword::from_plain(ID, abilities)
}

pub const ID: keywords::KeywordId = keywords::KeywordId("702.4/double-strike");

fn abilities(_: &keywords::Keyword) -> Vec<effects::Modification> {
    vec![
        effects::Modification::Rule(rules::RuleChange {
            target: rules::Target::Definition(FIRST_COMBAT_DAMAGE_STEP),
            change: rules::Change::Allow {
                holder: events::JoinCombatDamageStep::CREATURE.into(),
                when: rules::Condition::True,
            },
        }),
        effects::Modification::Rule(rules::RuleChange {
            target: rules::Target::Definition(ASSIGNS_AGAIN),
            change: rules::Change::Allow {
                holder: events::JoinCombatDamageStep::CREATURE.into(),
                when: rules::Condition::True,
            },
        }),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_usage() {
        assert_eq!(super::r702_4b_double_strike().id, super::ID);
        assert_eq!(
            super::r702_4b_double_strike().abilities(),
            super::abilities(&super::r702_4b_double_strike())
        );
    }
}
