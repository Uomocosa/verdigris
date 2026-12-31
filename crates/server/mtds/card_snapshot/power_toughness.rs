use verdigris_rule_engine::cards;

use crate::CardSnapshot;

pub fn power_toughness(card: &CardSnapshot) -> Option<cards::PowerToughness> {
    card.current_power_toughness
        .or_else(|| {
            card.current_characteristics.as_ref().and_then(|current| current.power_toughness)
        })
        .or_else(|| card.printed_power_toughness())
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_rule_engine::cards;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::{CardSnapshot, CardVisibility};

    use super::power_toughness;

    #[test]
    fn test_usage() {
        let card = CardSnapshot::from_engine(
            Entity::PLACEHOLDER,
            Some((GRIZZLY_BEARS.definition)()),
            None,
            None,
            None,
            None,
            CardVisibility::Front,
            false,
            false,
        );
        assert_eq!(
            power_toughness(&card),
            Some(cards::PowerToughness {
                power: 2,
                toughness: 2
            })
        );
    }
}
