use crate::events;
use crate::rules;
use crate::terms;

pub fn attack_as_though_it_had_haste(all: &terms::All) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(rules::RuleChange {
            target: rules::Target::Restriction(events::attack::SUMMONING_SICK),
            change: rules::Change::AsThough {
                holder: events::Attack::ATTACKER.into(),
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::card_text;

    use crate::creature;
    use crate::events;
    use crate::rules;

    use super::attack_as_though_it_had_haste;

    #[test]
    fn test_usage() {
        let ability = attack_as_though_it_had_haste(&card_text::all(creature()));
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(rules::RuleChange {
                target: rules::Target::Restriction(events::attack::SUMMONING_SICK),
                change: rules::Change::AsThough {
                    holder: events::Attack::ATTACKER.into(),
                },
            })
        );
    }
}
