use verdigris_rule_engine::cards::{CardDefinition, CardType, Color, Supertype};

use crate::MagicMatch;

pub fn commander_names() -> Vec<String> {
    let definitions: Vec<CardDefinition> = verdigris_rule_engine::testing::ALL_CARDS
        .iter()
        .map(|card| CardDefinition::from(*card))
        .collect();
    let mut scored: Vec<(usize, String)> = Vec::new();
    for definition in &definitions {
        let name = definition.name.as_str();
        if name.starts_with("Test ") || name.contains("Token") {
            continue;
        }
        if !matches!(definition, CardDefinition::Single(_)) {
            continue;
        }
        if !definition.type_line.supertypes.contains(&Supertype::Legendary)
            || !definition.type_line.types.contains(&CardType::Creature)
        {
            continue;
        }
        let identity = MagicMatch::color_identity(definition);
        let has_a_basic_land = identity.iter().any(|color| *color != Color::White);
        if identity.is_empty() || !has_a_basic_land {
            continue;
        }
        let count = MagicMatch::commander_pool_from(&definitions, &identity, name).len();
        scored.push((count, name.to_owned()));
    }
    scored.sort_by(|(left_count, left_name), (right_count, right_name)| {
        right_count.cmp(left_count).then_with(|| left_name.cmp(right_name))
    });
    scored.into_iter().take(2).map(|(_, name)| name).collect()
}

#[cfg(test)]
mod tests {
    use super::commander_names;

    #[test]
    fn test_usage() {
        let names = commander_names();
        assert_eq!(
            names.len(),
            2,
            "two commanders are picked by how many cards fit their colours: {names:?}"
        );
        assert_ne!(names[0], names[1]);
    }
}
