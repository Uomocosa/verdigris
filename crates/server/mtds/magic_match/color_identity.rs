use verdigris_rule_engine::cards::{CardDefinition, Color, LandType};

pub fn color_identity(definition: &CardDefinition) -> Vec<Color> {
    let mut colors = definition.colors();
    for subtype in definition.type_line.subtypes.iter().copied() {
        if let Some(land) = LandType::from_subtype(subtype) {
            let color = land.color();
            if !colors.contains(&color) {
                colors.push(color);
            }
        }
    }
    colors.sort_by_key(|color| match color {
        Color::White => 0,
        Color::Blue => 1,
        Color::Black => 2,
        Color::Red => 3,
        Color::Green => 4,
    });
    colors.dedup();
    colors
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::testing::FOREST;

    use crate::MagicMatch;

    use super::color_identity;

    #[test]
    fn test_usage() {
        let forest = verdigris_rule_engine::cards::CardDefinition::from(FOREST);
        assert_eq!(
            color_identity(&forest),
            vec![verdigris_rule_engine::cards::Color::Green]
        );
        assert_eq!(
            MagicMatch::color_identity(&forest),
            vec![verdigris_rule_engine::cards::Color::Green]
        );
    }
}
