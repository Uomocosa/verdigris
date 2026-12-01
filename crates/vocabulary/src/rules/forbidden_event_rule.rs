use atomic_delegate_macros::atomic_delegates;

use crate::effects;
use crate::rules;

/// An event rule with the condition it forbids, waiting for a restriction id.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ForbiddenEventRule {
    pub(crate) event: rules::EventId,
    pub(crate) holder: rules::ArgRef,
    pub(crate) condition: rules::Condition,
}

#[atomic_delegates]
impl ForbiddenEventRule {
    #[must_use]
    pub fn citing(self, id: rules::RestrictionId) -> effects::Modification {}
}

#[cfg(test)]
mod tests {
    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::rules::traits::event::Event;

    use super::ForbiddenEventRule;

    #[test]
    fn test_usage() {
        let rule = ForbiddenEventRule {
            event: events::Attack::ID,
            holder: events::Attack::ATTACKER.into(),
            condition: rules::Condition::True,
        };
        let id = rules::RestrictionId::rule("702.3b/defender");
        let modification = rule.citing(id);
        assert_eq!(
            modification,
            effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::event::<events::Attack>(),
                change: rules::Change::Restrict {
                    holder: events::Attack::ATTACKER.into(),
                    restriction: id.restriction(!rules::Condition::True),
                },
            })
        );
    }
}
