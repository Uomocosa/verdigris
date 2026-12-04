use crate::logic;
use crate::terms;

pub fn colors(definition: &logic::CardDefinition) -> Vec<terms::Color> {
    let mana_symbols_by_color = [
        (definition.cost.white, terms::Color::White),
        (definition.cost.blue, terms::Color::Blue),
        (definition.cost.black, terms::Color::Black),
        (definition.cost.red, terms::Color::Red),
        (definition.cost.green, terms::Color::Green),
    ];
    mana_symbols_by_color
        .into_iter()
        .filter(|(mana_symbols, _)| *mana_symbols > 0)
        .map(|(_, color)| color)
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::logic;
    use crate::terms;

    use super::colors;

    #[test]
    fn test_usage() {
        let multicolored = cards::creature(
            "Watchwolf",
            logic::Cost {
                green: 1,
                white: 1,
                ..logic::Cost::default()
            },
            terms::PowerToughness {
                power: 3,
                toughness: 3,
            },
        );
        assert_eq!(
            colors(&multicolored),
            vec![terms::Color::White, terms::Color::Green]
        );
        let colorless = cards::artifact_creature(
            "Darksteel Myr",
            logic::Cost {
                generic: 3,
                ..logic::Cost::default()
            },
            terms::PowerToughness {
                power: 0,
                toughness: 1,
            },
        );
        assert_eq!(colors(&colorless), Vec::new());
    }
}
