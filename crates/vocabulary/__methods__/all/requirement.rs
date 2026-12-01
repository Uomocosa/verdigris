use crate::logic::event::Event;
use crate::terms;

pub fn requirement<E: Event>(all: &terms::All) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<E>(),
            change: terms::Change::Must,
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::card_text;

    use crate::creature;
    use crate::events;

    use super::requirement;

    #[test]
    fn test_usage() {
        let ability = requirement::<events::Attack>(&card_text::all(creature()));
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Attack>(),
                change: terms::Change::Must,
            })
        );
    }
}
