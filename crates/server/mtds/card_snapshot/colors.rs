use verdigris_rule_engine::cards;

use crate::CardSnapshot;

pub fn colors(card: &CardSnapshot) -> Vec<cards::Color> {
    card.current_characteristics.as_ref().map_or_else(
        || card.definition.as_ref().map_or_else(Vec::new, cards::CardDefinition::colors),
        |current| current.colors.clone(),
    )
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_rule_engine::cards;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::{CardSnapshot, CardVisibility};

    use super::colors;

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
        assert_eq!(colors(&card), vec![cards::Color::Green]);
    }
}
