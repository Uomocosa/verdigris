use crate::abilities;
use crate::cards;

pub fn triggered(
    mut definition: cards::CardDefinition,
    ability: abilities::TriggeredAbility,
) -> cards::CardDefinition {
    definition.text.push(abilities::Ability::Triggered(ability));
    definition
}

#[cfg(test)]
mod tests {
    use crate::YOU;
    use crate::abilities;
    use crate::another_creature;
    use crate::cards;

    use super::triggered;

    #[test]
    fn test_usage() {
        let definition = cards::creature(
            "Grizzly Bears",
            cards::Cost {
                generic: 1,
                green: 1,
                ..cards::Cost::default()
            },
            cards::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        let ability = abilities::TriggeredAbility {
            event: another_creature().enters(),
            intervening_if: None,
            effect: YOU.gain_life(1),
        };
        assert_eq!(
            triggered(definition, ability.clone())
                .triggered_abilities()
                .cloned()
                .collect::<Vec<_>>(),
            [ability]
        );
    }
}
