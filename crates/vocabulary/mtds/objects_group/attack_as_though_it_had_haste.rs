use crate::events;
use crate::logic;
use crate::terms;

pub fn attack_as_though_it_had_haste(all: &logic::ObjectsGroup) -> terms::Continuous {
    terms::Continuous::new(
        all,
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Restriction(events::attack::SUMMONING_SICK),
            change: terms::Change::AsThough {
                holder: events::Attack::ATTACKER.into(),
            },
        }),
    )
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::card_text;

    use crate::creature;
    use crate::events;

    use super::attack_as_though_it_had_haste;

    #[test]
    fn test_usage() {
        let ability = attack_as_though_it_had_haste(&card_text::all(creature()));
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(events::attack::SUMMONING_SICK),
                change: terms::Change::AsThough {
                    holder: events::Attack::ATTACKER.into(),
                },
            })
        );
    }
}
