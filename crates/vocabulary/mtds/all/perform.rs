use crate::logic;
use crate::logic::event::Event;
use crate::terms;

pub fn perform<E: Event>(all: &terms::All) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<E>(),
            change: terms::Change::Perform {
                when: logic::Condition::True,
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use crate::card_text;

    use crate::creature;
    use crate::events;

    use super::perform;

    #[test]
    fn test_usage() {
        let ability = perform::<events::Draw>(&card_text::all(creature()));
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Draw>(),
                change: terms::Change::Perform {
                    when: logic::Condition::True,
                },
            })
        );
    }
}
