use verdigris_rule_engine::cards::{CardDefinition, Color};

use crate::MagicMatch;

pub fn commander_pool(identity: &[Color], excluded: &str) -> Vec<CardDefinition> {
    let definitions: Vec<CardDefinition> = verdigris_rule_engine::testing::ALL_CARDS
        .iter()
        .map(|card| CardDefinition::from(*card))
        .collect();
    MagicMatch::commander_pool_from(&definitions, identity, excluded)
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards::Color;

    use super::commander_pool;

    #[test]
    fn test_usage() {
        let green = commander_pool(&[Color::Green], "Green-Red");
        assert_ne!(green, Vec::new());
        assert!(green.iter().all(|definition| definition.name.as_str() != "Forest"));
    }
}
