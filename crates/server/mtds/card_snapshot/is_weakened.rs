use crate::CardSnapshot;

pub fn is_weakened(card: &CardSnapshot) -> bool {
    card.current_power_toughness.is_some_and(|current| {
        card.printed_power_toughness().is_some_and(|printed| {
            current.power < printed.power || current.toughness < printed.toughness
        })
    })
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_rule_engine::cards;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::{CardSnapshot, CardVisibility};

    use super::is_weakened;

    #[test]
    fn test_usage() {
        let card = CardSnapshot::from_engine(
            Entity::PLACEHOLDER,
            Some((GRIZZLY_BEARS.definition)()),
            Some(cards::PowerToughness {
                power: 1,
                toughness: 2,
            }),
            None,
            None,
            None,
            CardVisibility::Front,
            false,
            false,
        );
        assert!(is_weakened(&card));
    }
}
