use crate::BATTLEFIELD;
use crate::card_text;
use crate::events;
use crate::terms;

pub fn enter_tapped(all: &terms::All) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<events::MoveToZone>(),
            change: terms::Change::Modify {
                holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
                when: card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO),
                modification: terms::EnteringModification::EntersTapped,
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::card_text;
    use crate::creature;
    use crate::events;
    use crate::terms;

    use super::enter_tapped;

    #[test]
    fn test_usage() {
        let ability = enter_tapped(&card_text::all(creature()));
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::MoveToZone>(),
                change: terms::Change::Modify {
                    holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
                    when: card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO),
                    modification: terms::EnteringModification::EntersTapped,
                },
            })
        );
    }
}
