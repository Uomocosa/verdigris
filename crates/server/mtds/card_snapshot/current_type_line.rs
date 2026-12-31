use verdigris_rule_engine::cards;

use crate::CardSnapshot;

pub fn current_type_line(card: &CardSnapshot) -> String {
    card.current_characteristics.as_ref().map_or_else(
        || card.type_line(),
        |current| {
            cards::TypeLine {
                supertypes: current.supertypes.clone(),
                types: current.types.clone(),
                subtypes: current.subtypes.listed.clone(),
            }
            .to_string()
        },
    )
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::{CardSnapshot, CardVisibility};

    use super::current_type_line;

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
        assert_eq!(current_type_line(&card), card.type_line());
    }
}
