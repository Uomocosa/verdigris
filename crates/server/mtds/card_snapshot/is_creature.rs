use verdigris_rule_engine::cards;

use crate::CardSnapshot;

pub fn is_creature(card: &CardSnapshot) -> bool {
    card.current_characteristics.as_ref().map_or_else(
        || {
            card.definition.as_ref().is_some_and(|definition| {
                definition.type_line.types.contains(&cards::CardType::Creature)
            })
        },
        |current| current.types.contains(&cards::CardType::Creature),
    )
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::{CardSnapshot, CardVisibility};

    use super::is_creature;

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
        assert!(is_creature(&card));
    }
}
