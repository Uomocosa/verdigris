use verdigris_rule_engine::cards::{CardDefinition, CardType, Color, Supertype};

use crate::MagicMatch;

pub fn commander_pool_from(
    definitions: &[CardDefinition],
    identity: &[Color],
    excluded: &str,
) -> Vec<CardDefinition> {
    let mut pool: Vec<CardDefinition> = Vec::new();
    for definition in definitions {
        let name = definition.name.as_str();
        if name == excluded || name.starts_with("Test ") || name.contains("Token") {
            continue;
        }
        if !matches!(definition, CardDefinition::Single(_)) {
            continue;
        }
        let is_basic_land = definition.type_line.supertypes.contains(&Supertype::Basic)
            && definition.type_line.types.contains(&CardType::Land);
        if is_basic_land {
            continue;
        }
        if MagicMatch::color_identity(definition).iter().all(|color| identity.contains(color)) {
            pool.push(definition.clone());
        }
    }
    pool
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards::Color;

    use super::commander_pool_from;

    #[test]
    fn test_usage() {
        let definitions: Vec<verdigris_rule_engine::cards::CardDefinition> =
            verdigris_rule_engine::testing::ALL_CARDS
                .iter()
                .map(|card| verdigris_rule_engine::cards::CardDefinition::from(*card))
                .collect();
        assert_ne!(
            commander_pool_from(&definitions, &[Color::Green], "Green-Red"),
            Vec::new()
        );
    }
}
