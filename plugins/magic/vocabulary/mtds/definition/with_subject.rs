use crate::logic;
use crate::terms;

pub fn with_subject<E: logic::RoleSet>(
    definition: &logic::Definition<E>,
    subject: impl Into<terms::ArgRef>,
) -> logic::Definition<E> {
    fn rewrite(
        condition: logic::Condition,
        subject: terms::ArgRef,
        found: &mut bool,
    ) -> logic::Condition {
        match condition {
            logic::Condition::EventIs(event, _) => {
                *found = true;
                logic::Condition::EventIs(event, subject)
            }
            logic::Condition::All(conditions) => logic::Condition::All(
                conditions
                    .into_iter()
                    .map(|condition| rewrite(condition, subject, found))
                    .collect(),
            ),
            logic::Condition::Any(conditions) => logic::Condition::Any(
                conditions
                    .into_iter()
                    .map(|condition| rewrite(condition, subject, found))
                    .collect(),
            ),
            logic::Condition::Not(condition) => {
                logic::Condition::Not(Box::new(rewrite(*condition, subject, found)))
            }
            other => other,
        }
    }
    let subject = subject.into();
    let mut found = false;
    let condition = rewrite(definition.condition(), subject, &mut found);
    assert!(
        found,
        "with_subject needs an event the definition starts from; a named definition keeps its own subject"
    );
    logic::Definition::from(condition)
}

#[cfg(test)]
mod tests {
    use crate::ATTACK;
    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    use super::with_subject;

    #[test]
    fn test_usage() {
        assert_eq!(
            with_subject(&events::Attack::happens(), events::Attack::PLAYER).condition(),
            logic::Condition::EventIs(
                events::Attack::ID,
                terms::ArgRef::Arg(events::Attack::PLAYER)
            )
        );
        let after_and = events::Attack::happens() & logic::Condition::True;
        assert_eq!(
            with_subject(&after_and, events::Attack::PLAYER).condition(),
            logic::Condition::EventIs(
                events::Attack::ID,
                terms::ArgRef::Arg(events::Attack::PLAYER)
            ) & logic::Condition::True
        );
    }

    #[test]
    #[should_panic(expected = "with_subject needs an event")]
    fn with_subject_on_a_named_definition_panics() {
        let _ = with_subject(&ATTACK, events::Attack::PLAYER);
    }
}
