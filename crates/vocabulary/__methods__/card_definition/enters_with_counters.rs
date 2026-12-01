use crate::cards;
use crate::terms;

pub fn enters_with_counters(
    definition: &cards::CardDefinition,
) -> impl Iterator<Item = terms::CounterAmount> + '_ {
    definition.text.iter().filter_map(|ability| {
        let terms::Ability::Static(terms::StaticAbility::Replacement(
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
    use crate::terms;

    use crate::{PLUS_ONE_PLUS_ONE, cards};

    use super::enters_with_counters;

    #[test]
    fn test_usage() {
        let definition = cards::creature(
            "Spike Feeder",
            cards::Cost {
                generic: 1,
                green: 2,
                ..cards::Cost::default()
            },
            cards::PowerToughness {
                power: 0,
                toughness: 0,
            },
        )
        .abilities([terms::Ability::from(card_text::enters_with(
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
