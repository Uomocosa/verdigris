use crate::CardSnapshot;

pub fn keywords_now(card: &CardSnapshot) -> Vec<verdigris_rule_engine::keywords::Keyword> {
    card.current_characteristics.as_ref().map_or_else(
        || {
            card.definition
                .as_ref()
                .map_or_else(Vec::new, |definition| definition.keywords().collect())
        },
        |current| current.keywords.clone(),
    )
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::{CardSnapshot, CardVisibility};

    use super::keywords_now;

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
        assert_eq!(keywords_now(&card), Vec::new());
    }
}
