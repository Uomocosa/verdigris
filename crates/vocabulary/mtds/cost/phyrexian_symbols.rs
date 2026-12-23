use crate::logic;
use crate::terms;

pub fn phyrexian_symbols(cost: &logic::Cost) -> Vec<terms::ManaSymbol> {
    let mut symbols = Vec::new();
    for (color, count) in [
        terms::Color::White,
        terms::Color::Blue,
        terms::Color::Black,
        terms::Color::Red,
        terms::Color::Green,
    ]
    .iter()
    .zip(cost.phyrexian.iter())
    {
        for _ in 0..*count {
            symbols.push(terms::ManaSymbol::Phyrexian(*color));
        }
    }
    let mut counts = cost.phyrexian_hybrid.iter();
    for first in [
        terms::Color::White,
        terms::Color::Blue,
        terms::Color::Black,
        terms::Color::Red,
        terms::Color::Green,
    ] {
        for second in [
            terms::Color::White,
            terms::Color::Blue,
            terms::Color::Black,
            terms::Color::Red,
            terms::Color::Green,
        ] {
            if logic::phyrexian_index(first) < logic::phyrexian_index(second) {
                let count = counts.next().copied().unwrap_or(0);
                for _ in 0..count {
                    symbols.push(terms::ManaSymbol::PhyrexianHybrid(first, second));
                }
            }
        }
    }
    symbols
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::phyrexian_symbols;

    #[test]
    fn test_usage() {
        assert_eq!(phyrexian_symbols(&cost![1, G]), Vec::new());
        assert_eq!(
            phyrexian_symbols(&logic::Cost::default().with_phyrexian(terms::Color::Red)),
            vec![terms::ManaSymbol::Phyrexian(terms::Color::Red)]
        );
        let tamiyo = logic::Cost {
            generic: 2,
            green: 1,
            blue: 1,
            ..logic::Cost::default()
        }
        .with_phyrexian_hybrid(terms::Color::Green, terms::Color::Blue);
        assert_eq!(
            phyrexian_symbols(&tamiyo),
            vec![terms::ManaSymbol::PhyrexianHybrid(
                terms::Color::Blue,
                terms::Color::Green,
            )]
        );
        let nissa = logic::Cost {
            generic: 3,
            green: 2,
            ..logic::Cost::default()
        }
        .with_phyrexian(terms::Color::Green)
        .with_phyrexian(terms::Color::Green);
        assert_eq!(
            phyrexian_symbols(&nissa),
            vec![
                terms::ManaSymbol::Phyrexian(terms::Color::Green),
                terms::ManaSymbol::Phyrexian(terms::Color::Green),
            ]
        );
    }
}
