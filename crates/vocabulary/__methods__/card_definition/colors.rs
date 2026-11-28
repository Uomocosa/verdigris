use crate::cards;

pub fn colors(definition: &cards::CardDefinition) -> Vec<cards::Color> {
    let mana_symbols_by_color = [
        (definition.cost.white, cards::Color::White),
        (definition.cost.blue, cards::Color::Blue),
        (definition.cost.black, cards::Color::Black),
        (definition.cost.red, cards::Color::Red),
        (definition.cost.green, cards::Color::Green),
    ];
    mana_symbols_by_color
        .into_iter()
        .filter(|(mana_symbols, _)| *mana_symbols > 0)
        .map(|(_, color)| color)
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::cards;

    use super::colors;

    #[test]
    fn test_usage() {
        let multicolored = cards::creature(
            "Watchwolf",
            cards::Cost {
                green: 1,
                white: 1,
                ..cards::Cost::default()
            },
            cards::PowerToughness {
                power: 3,
                toughness: 3,
            },
        );
        assert_eq!(
            colors(&multicolored),
            vec![cards::Color::White, cards::Color::Green]
        );
        let colorless = cards::artifact_creature(
            "Darksteel Myr",
            cards::Cost {
                generic: 3,
                ..cards::Cost::default()
            },
            cards::PowerToughness {
                power: 0,
                toughness: 1,
            },
        );
        assert_eq!(colors(&colorless), Vec::new());
    }
}
