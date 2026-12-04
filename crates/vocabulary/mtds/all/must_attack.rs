use crate::events;
use crate::terms;

pub fn must_attack(all: &terms::All) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<events::Attack>(),
            change: terms::Change::Must,
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::logic::event::Event;
    use crate::terms;

    use crate::card_text;

    use crate::creature;
    use crate::events;

    use super::must_attack;

    #[test]
    fn test_usage() {
        let ability = must_attack(&card_text::all(creature()));
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Attack>(),
                change: terms::Change::Must,
            })
        );
        assert_eq!(events::Attack::ID, terms::EventId("508.1a/attack"));
    }
}
