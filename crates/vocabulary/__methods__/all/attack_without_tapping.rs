use crate::events;
use crate::logic;
use crate::logic::event::Event;
use crate::terms;

pub fn attack_without_tapping(all: &terms::All) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<events::Tap>(),
            change: terms::Change::Skip {
                when: logic::Condition::CausedBy(events::Attack::ID),
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::attack_without_tapping;
    use crate::card_text;
    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    #[test]
    fn test_usage() {
        let ability = attack_without_tapping(&card_text::all(card_text::creature()));
        assert_eq!(ability.filter, card_text::creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Tap>(),
                change: terms::Change::Skip {
                    when: logic::Condition::CausedBy(events::Attack::ID),
                },
            }),
        );
    }
}
