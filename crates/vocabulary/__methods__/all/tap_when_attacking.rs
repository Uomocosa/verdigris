use crate::effects;
use crate::events;
use crate::rules;
use crate::rules::traits::event::Event;
use crate::terms;

pub fn tap_when_attacking(all: &terms::All) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: effects::Modification::Rule(rules::RuleChange {
            target: rules::Target::event::<events::Tap>(),
            change: rules::Change::Perform {
                when: rules::Condition::CausedBy(events::Attack::ID),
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
    use crate::rules::traits::event::Event;

    use super::tap_when_attacking;

    #[test]
    fn test_usage() {
        let ability = tap_when_attacking(&card_text::all(creature()));
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::event::<events::Tap>(),
                change: rules::Change::Perform {
                    when: rules::Condition::CausedBy(events::Attack::ID),
                },
            }),
        );
    }
}
