use std::fmt;

use crate::logic;
use crate::terms;

pub fn display_fmt(line: &logic::TypeLine, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    let mut parts: Vec<&str> = line
        .supertypes
        .iter()
        .map(|supertype| match supertype {
            terms::Supertype::Basic => "Basic",
            terms::Supertype::Legendary => "Legendary",
            terms::Supertype::Ongoing => "Ongoing",
            terms::Supertype::Snow => "Snow",
            terms::Supertype::World => "World",
        })
        .collect();
    parts.extend(line.types.iter().map(|card_type| match card_type {
        terms::CardType::Creature => "Creature",
        terms::CardType::Instant => "Instant",
        terms::CardType::Sorcery => "Sorcery",
        terms::CardType::Land => "Land",
        terms::CardType::Artifact => "Artifact",
        terms::CardType::Enchantment => "Enchantment",
        terms::CardType::Planeswalker => "Planeswalker",
        terms::CardType::Conspiracy => "Conspiracy",
        terms::CardType::Kindred => "Kindred",
    }));
    let mut text = parts.join(" ");
    if !line.subtypes.is_empty() {
        text.push_str(" — ");
        let subtypes: Vec<String> = line
            .subtypes
            .iter()
            .map(|subtype| {
                (**subtype)
                    .rsplit('/')
                    .next()
                    .unwrap_or("")
                    .split('-')
                    .map(|word| {
                        let mut chars = word.chars();
                        chars.next().map_or_else(String::new, |first| {
                            first.to_uppercase().chain(chars).collect()
                        })
                    })
                    .collect::<Vec<String>>()
                    .join(" ")
            })
            .collect();
        text.push_str(&subtypes.join(" "));
    }
    write!(formatter, "{text}")
}

// no test_usage necessary
