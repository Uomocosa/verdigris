use crate::logic;
use crate::terms;

const NOT_A_NAMED_DEFINITION: terms::DefinitionId = terms::DefinitionId("not-a-named-definition");
const NO_EVENT_HOLDER: terms::ArgRef = terms::ArgRef::Arg(terms::ArgId("no-event-holder"));

pub fn widened<E: logic::RoleSet>(
    definition: &logic::Definition<E>,
    when: logic::Condition,
) -> terms::Modification {
    let id = definition.named().map_or(NOT_A_NAMED_DEFINITION, |named| named.id);
    let holder = definition.events().first().map_or(NO_EVENT_HOLDER, |(_, holder)| *holder);
    terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::Definition(id),
        change: terms::Change::Allow { holder, when },
    })
}

#[cfg(test)]
mod tests {
    use crate::ATTACKS_ALONE;
    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    use super::widened;

    #[test]
    fn test_usage() {
        assert_eq!(
            widened(&ATTACKS_ALONE, logic::Condition::True),
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Definition(terms::DefinitionId("506.5/attacks-alone")),
                change: terms::Change::Allow {
                    holder: events::Attack::HOLDER,
                    when: logic::Condition::True,
                },
            })
        );
        let combined = ATTACKS_ALONE & !logic::Condition::True;
        let terms::Modification::Rule(change) = widened(&combined, logic::Condition::True) else {
            panic!("a rule change");
        };
        assert_eq!(
            change.target,
            terms::Target::Definition(terms::DefinitionId("not-a-named-definition"))
        );
    }
}
