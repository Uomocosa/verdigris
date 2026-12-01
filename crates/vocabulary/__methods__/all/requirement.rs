use crate::effects;
use crate::rules;
use crate::rules::traits::event::Event;
use crate::terms;

pub fn requirement<E: Event>(all: &terms::All) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: effects::Modification::Rule(rules::RuleChange {
            target: rules::Target::event::<E>(),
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

    use super::requirement;

    #[test]
    fn test_usage() {
        let ability = requirement::<events::Attack>(&card_text::all(creature()));
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::event::<events::Attack>(),
                change: rules::Change::Must,
            })
        );
    }
}
