use crate::effects;
use crate::rules;

pub fn citing(
    forbidden: rules::ForbiddenEventRule,
    id: rules::RestrictionId,
) -> effects::Modification {
    effects::Modification::Rule(rules::RuleChange {
        target: rules::Target::Event(forbidden.event),
        change: rules::Change::Restrict {
            holder: forbidden.holder,
            restriction: id.restriction(!forbidden.condition),
        },
    })
}

#[cfg(test)]
mod tests {
    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::rules::traits::event::Event;

    use super::citing;

    #[test]
    fn test_usage() {
        let forbidden = rules::ForbiddenEventRule {
            event: events::DeclareBlocker::ID,
            holder: events::DeclareBlocker::ATTACKER.into(),
            condition: rules::Condition::True,
        };
        let id = rules::RestrictionId::rule("702.9b/blockers");
        let modification = citing(forbidden, id);
        let effects::Modification::Rule(change) = modification else {
            panic!("a citing event rule is a rule change");
        };
        assert_eq!(
            change.target,
            rules::Target::event::<events::DeclareBlocker>()
        );
        assert_eq!(
            change.change,
            rules::Change::Restrict {
                holder: events::DeclareBlocker::ATTACKER.into(),
                restriction: id.restriction(!rules::Condition::True),
            }
        );
    }
}
