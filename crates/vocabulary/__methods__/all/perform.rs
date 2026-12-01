use crate::effects;
use crate::rules;
use crate::rules::traits::event::Event;
use crate::terms;

pub fn perform<E: Event>(all: &terms::All) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: effects::Modification::Rule(rules::RuleChange {
            target: rules::Target::event::<E>(),
            change: rules::Change::Perform {
                when: rules::Condition::True,
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;

    use crate::creature;
    use crate::effects;
    use crate::events;
    use crate::rules;

    use super::perform;

    #[test]
    fn test_usage() {
        let ability = perform::<events::Draw>(&card_text::all(creature()));
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::event::<events::Draw>(),
                change: rules::Change::Perform {
                    when: rules::Condition::True,
                },
            })
        );
    }
}
