use crate::CardSnapshot;

pub fn lost_keywords(card: &CardSnapshot) -> Vec<verdigris_rule_engine::keywords::Keyword> {
    let current = card.keywords_now();
    card.definition.as_ref().map_or_else(Vec::new, |definition| {
        definition.keywords().filter(|keyword| !current.contains(keyword)).collect()
    })
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use crate::{CardSnapshot, CardVisibility};

    use super::lost_keywords;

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
        assert_eq!(lost_keywords(&card), Vec::new());
    }
}
