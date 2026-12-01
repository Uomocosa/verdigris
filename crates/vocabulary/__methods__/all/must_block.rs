use crate::effects;
use crate::events;
use crate::rules;
use crate::terms;

pub fn must_block(all: &terms::All) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: effects::Modification::Rule(rules::RuleChange {
            target: rules::Target::event::<events::DeclareBlocker>(),
            change: rules::Change::Must,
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

    use super::must_block;

    #[test]
    fn test_usage() {
        let ability = must_block(&card_text::all(creature()));
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::event::<events::DeclareBlocker>(),
                change: rules::Change::Must,
            })
        );
        assert_eq!(
            events::DeclareBlocker::ID,
            rules::EventId("509.1a/declare-blocker")
        );
    }
}
