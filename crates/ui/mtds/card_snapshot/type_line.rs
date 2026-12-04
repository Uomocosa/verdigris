use std::fs;

use verdigris_rule_engine::cards;

const CARD_ASSET_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/cards/");

pub fn type_line(name: &str, line: &cards::TypeLine) -> String {
    let snake_name = name.to_lowercase().replace(' ', "_");
    let table = fs::read_to_string(format!("{CARD_ASSET_DIR}type_lines.txt")).unwrap_or_default();
    let printed = table
        .lines()
        .find_map(|row| {
            row.split_once('=').filter(|(key, _)| *key == snake_name).map(|(_, value)| value)
        })
        .map(str::to_owned);
    if let Some(value) = printed {
        return value;
    }
    let mut parts: Vec<&str> = line
        .supertypes
        .iter()
        .map(|supertype| match supertype {
            cards::Supertype::Basic => "Basic",
            cards::Supertype::Legendary => "Legendary",
            cards::Supertype::Ongoing => "Ongoing",
            cards::Supertype::Snow => "Snow",
            cards::Supertype::World => "World",
        })
        .collect();
    parts.extend(line.types.iter().map(|card_type| match card_type {
        cards::CardType::Creature => "Creature",
        cards::CardType::Instant => "Instant",
        cards::CardType::Sorcery => "Sorcery",
        cards::CardType::Land => "Land",
        cards::CardType::Artifact => "Artifact",
        cards::CardType::Enchantment => "Enchantment",
        cards::CardType::Planeswalker => "Planeswalker",
    }));
    let mut text = parts.join(" ");
    if !line.subtypes.is_empty() {
        text.push_str(" — ");
        let subtypes: Vec<String> = line
            .subtypes
            .iter()
            .map(|subtype| {
                let label = (**subtype).rsplit('/').next().unwrap_or("");
                let mut chars = label.chars();
                chars.next().map_or_else(String::new, |first| {
                    first.to_uppercase().chain(chars).collect()
                })
            })
            .collect();
        text.push_str(&subtypes.join(" "));
    }
    text
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards;

    use crate::CardSnapshot;

    #[test]
    fn test_usage() {
        let forest = cards::TypeLine {
            supertypes: vec![cards::Supertype::Basic],
            types: vec![cards::CardType::Land],
            subtypes: vec![cards::FOREST],
        };
        assert_eq!(
            CardSnapshot::type_line("Forest", &forest),
            "Basic Land — Forest"
        );
        let bears = cards::TypeLine {
            types: vec![cards::CardType::Creature],
            ..cards::TypeLine::default()
        };
        assert_eq!(
            CardSnapshot::type_line("Grizzly Bears", &bears),
            "Creature — Bear"
        );
        let human = cards::TypeLine {
            types: vec![cards::CardType::Creature],
            subtypes: vec![cards::HUMAN],
            ..cards::TypeLine::default()
        };
        assert_eq!(
            CardSnapshot::type_line("Unknown Card", &human),
            "Creature — Human"
        );
        assert_eq!(
            CardSnapshot::type_line("Unknown Card", &cards::TypeLine::default()),
            ""
        );
    }
}
