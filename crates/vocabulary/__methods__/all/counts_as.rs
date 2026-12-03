use crate::logic;
use crate::terms;

const NOT_A_NAMED_DEFINITION: terms::DefinitionId = terms::DefinitionId("not-a-named-definition");
const NO_EVENT_HOLDER: terms::ArgRef = terms::ArgRef::Arg(terms::ArgId("no-event-holder"));

pub fn counts_as(all: &terms::All, definition: impl Into<logic::Definition>) -> terms::Continuous {
    let definition = definition.into();
    let id = definition.named().map_or(NOT_A_NAMED_DEFINITION, |named| named.id);
    let holder = definition.events().first().map_or(NO_EVENT_HOLDER, |(_, holder)| *holder);
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Definition(id),
            change: terms::Change::Allow {
                holder,
                when: logic::Condition::True,
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::ATTACKS_ALONE;
    use crate::YOU;
    use crate::card_text;
    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    use super::counts_as;

    #[test]
    fn test_usage() {
        let attacking_creatures_you_control =
            card_text::creature() & card_text::controlled_by(YOU) & card_text::attacking();
        let ability = counts_as(
            &card_text::all(attacking_creatures_you_control.clone()),
            ATTACKS_ALONE,
        );
        assert_eq!(ability.filter, attacking_creatures_you_control);
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Definition(terms::DefinitionId("506.5/attacks-alone")),
                change: terms::Change::Allow {
                    holder: events::Attack::HOLDER,
                    when: logic::Condition::True,
                },
            })
        );
    }
}
