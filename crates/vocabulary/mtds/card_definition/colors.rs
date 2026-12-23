use crate::logic;
use crate::terms;

pub fn colors(definition: &logic::CardDefinition) -> Vec<terms::Color> {
    let mut colors = Vec::new();
    let mana_symbols_by_color = [
        (definition.cost.white, terms::Color::White),
        (definition.cost.blue, terms::Color::Blue),
        (definition.cost.black, terms::Color::Black),
        (definition.cost.red, terms::Color::Red),
        (definition.cost.green, terms::Color::Green),
    ];
    for (mana_symbols, color) in mana_symbols_by_color {
        if mana_symbols > 0 {
            colors.push(color);
        }
    }
    let pairs = [
        (terms::Color::White, terms::Color::Blue),
        (terms::Color::White, terms::Color::Black),
        (terms::Color::White, terms::Color::Red),
        (terms::Color::White, terms::Color::Green),
        (terms::Color::Blue, terms::Color::Black),
        (terms::Color::Blue, terms::Color::Red),
        (terms::Color::Blue, terms::Color::Green),
        (terms::Color::Black, terms::Color::Red),
        (terms::Color::Black, terms::Color::Green),
        (terms::Color::Red, terms::Color::Green),
    ];
    for (pair, count) in pairs.iter().zip(definition.cost.phyrexian_hybrid.iter()) {
        if *count > 0 {
            let (first, second) = *pair;
            colors.push(first);
            colors.push(second);
        }
    }
    for (pair, count) in pairs.iter().zip(definition.cost.hybrid.iter()) {
        if *count > 0 {
            let (first, second) = *pair;
            colors.push(first);
            colors.push(second);
        }
    }
    colors.extend(definition.stated_colors.iter().copied());
    colors.sort_by_key(|color| match color {
        terms::Color::White => 0,
        terms::Color::Blue => 1,
        terms::Color::Black => 2,
        terms::Color::Red => 3,
        terms::Color::Green => 4,
    });
    colors.dedup();
    colors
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
        let hybrid = cards::creature(
            "Kaheera, the Orphanguard",
            logic::Cost {
                generic: 1,
                ..logic::Cost::default()
            }
            .with_hybrid(terms::Color::Green, terms::Color::White)
            .with_hybrid(terms::Color::Green, terms::Color::White),
            terms::PowerToughness {
                power: 3,
                toughness: 2,
            },
        );
        assert_eq!(
            colors(&hybrid),
            vec![terms::Color::White, terms::Color::Green],
            "202.2d: a hybrid mana symbol is all of its component colors"
        );
    }
}
