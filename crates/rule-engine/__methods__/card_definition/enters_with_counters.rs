use crate::abilities;
use crate::cards;
use crate::counters;

pub fn enters_with_counters(
    definition: &cards::CardDefinition,
) -> impl Iterator<Item = counters::CounterAmount> + '_ {
    definition.text.iter().filter_map(|ability| {
        let abilities::Ability::Static(abilities::StaticAbility::Replacement(
            abilities::Replacement::EntersWithCounters(amount),
        )) = ability
        else {
            return None;
        };
        Some(*amount)
    })
}

#[cfg(test)]
mod tests {
    use crate::counters;
    use crate::statics;
    use crate::{PLUS_ONE_PLUS_ONE, card, cards, cost, pt};

    use super::enters_with_counters;

    #[test]
    fn test_usage() {
        let definition = card! {
            cards::creature("Spike Feeder", cost![1, G, G], pt!(0, 0));
            statics::enters_with(2 * PLUS_ONE_PLUS_ONE),
        };
        assert_eq!(
            enters_with_counters(&definition).collect::<Vec<_>>(),
            vec![counters::CounterAmount {
                count: 2,
                kind: PLUS_ONE_PLUS_ONE,
            }]
        );
    }
}
