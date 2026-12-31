use verdigris_rule_engine::cards;

use crate::CardSnapshot;

pub fn is_instant(card: &CardSnapshot) -> bool {
    card.current_characteristics.as_ref().map_or_else(
        || {
            card.definition.as_ref().is_some_and(|definition| {
                definition.type_line.types.contains(&cards::CardType::Instant)
            })
        },
        |current| current.types.contains(&cards::CardType::Instant),
    )
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_rule_engine::testing::GIANT_GROWTH;

    use crate::{CardSnapshot, CardVisibility};

    use super::is_instant;

    #[test]
    fn test_usage() {
        let card = CardSnapshot::from_engine(
            Entity::PLACEHOLDER,
            Some((GIANT_GROWTH.definition)()),
            None,
            None,
            None,
            None,
            CardVisibility::Front,
            false,
            false,
        );
        assert!(is_instant(&card));
    }
}
