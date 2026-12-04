use crate::logic;
use crate::terms;

pub fn enters_with_counters(
    definition: &logic::CardDefinition,
) -> impl Iterator<Item = terms::CounterAmount> + '_ {
    definition.text.iter().filter_map(|ability| {
        let logic::Ability::Static(terms::StaticAbility::Replacement(
            terms::Replacement::EntersWithCounters(amount),
        )) = ability
        else {
            return None;
        };
        Some(*amount)
    })
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::card_text::cards;
    use crate::logic;
    use crate::terms;

    use crate::PLUS_ONE_PLUS_ONE;

    use super::enters_with_counters;

    #[test]
    fn test_usage() {
        let definition = cards::creature(
            "Spike Feeder",
            logic::Cost {
                generic: 1,
                green: 2,
                ..logic::Cost::default()
            },
            terms::PowerToughness {
                power: 0,
                toughness: 0,
            },
        )
        .abilities([logic::Ability::from(card_text::enters_with(
            2 * PLUS_ONE_PLUS_ONE,
        ))]);
        assert_eq!(
            enters_with_counters(&definition).collect::<Vec<_>>(),
            vec![terms::CounterAmount {
                count: 2,
                kind: PLUS_ONE_PLUS_ONE,
            }]
        );
    }
}
