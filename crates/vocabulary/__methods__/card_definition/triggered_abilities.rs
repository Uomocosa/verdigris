use crate::cards;
use crate::terms;

pub fn triggered_abilities(
    definition: &cards::CardDefinition,
) -> impl Iterator<Item = &terms::TriggeredAbility> {
    definition.text.iter().filter_map(|ability| match ability {
        terms::Ability::Triggered(triggered) => Some(triggered),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::card_text;

    use crate::YOU;
    use crate::another_creature;
    use crate::cards;

    use super::triggered_abilities;

    #[test]
    fn test_usage() {
        let ability = card_text::whenever(another_creature().enters(), YOU.gain_life(1));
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
        )
        .triggered(ability.clone());
        assert_eq!(
            triggered_abilities(&definition).cloned().collect::<Vec<_>>(),
            [ability]
        );
    }
}
