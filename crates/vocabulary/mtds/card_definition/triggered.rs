use crate::logic;
use crate::terms;

pub fn triggered(
    mut definition: logic::CardDefinition,
    ability: terms::TriggeredAbility,
) -> logic::CardDefinition {
    definition.text.push(logic::Ability::Triggered(Box::new(ability)));
    definition
}

#[cfg(test)]
mod tests {
    use crate::ENTER;
    use crate::card_text::cards;
    use crate::logic;
    use crate::terms;

    use crate::YOU;
    use crate::another_creature;

    use super::triggered;

    #[test]
    fn test_usage() {
        let definition = cards::creature(
            "Grizzly Bears",
            logic::Cost {
                generic: 1,
                green: 1,
                ..logic::Cost::default()
            },
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        let ability = terms::TriggeredAbility {
            event: another_creature().provided(ENTER).into(),
            intervening_if: None,
            effect: YOU.gain_life(1),
            functions_in: None,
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
