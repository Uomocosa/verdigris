use crate::logic;
use crate::terms;

pub fn triggered_abilities(
    definition: &logic::CardDefinition,
) -> impl Iterator<Item = &terms::TriggeredAbility> {
    definition.text.iter().filter_map(|ability| match ability {
        logic::Ability::Triggered(triggered) => Some(triggered),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::ENTERS;
    use crate::card_text::cards;
    use crate::logic;
    use crate::terms;

    use crate::card_text;

    use crate::YOU;
    use crate::another_creature;

    use super::triggered_abilities;

    #[test]
    fn test_usage() {
        let ability =
            card_text::whenever(another_creature().provided(ENTERS), |_| YOU.gain_life(1));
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
        )
        .triggered(ability.clone());
        assert_eq!(
            triggered_abilities(&definition).cloned().collect::<Vec<_>>(),
            [ability]
        );
    }
}
