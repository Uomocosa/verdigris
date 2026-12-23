use crate::logic;
use crate::terms;

pub fn printed_symbols(cost: &logic::Cost) -> Vec<terms::ManaSymbol> {
    let mut symbols = Vec::new();
    for _ in 0..cost.variable {
        symbols.push(terms::ManaSymbol::Variable(terms::VariableName::X));
    }
    if cost.generic > 0 {
        symbols.push(terms::ManaSymbol::Generic(cost.generic));
    }
    for ((count, color, plain), phyrexian) in [
        (cost.white, terms::Color::White, terms::ManaSymbol::White),
        (cost.blue, terms::Color::Blue, terms::ManaSymbol::Blue),
        (cost.black, terms::Color::Black, terms::ManaSymbol::Black),
        (cost.red, terms::Color::Red, terms::ManaSymbol::Red),
        (cost.green, terms::Color::Green, terms::ManaSymbol::Green),
    ]
    .into_iter()
    .zip(cost.phyrexian.iter().copied())
    {
        for _ in 0..phyrexian {
            symbols.push(terms::ManaSymbol::Phyrexian(color));
        }
        for _ in 0..count.saturating_sub(phyrexian) {
            symbols.push(plain);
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
    let mut counts = cost.hybrid.iter();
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
                    symbols.push(terms::ManaSymbol::Hybrid(first, second));
                }
            }
        }
    }
    for _ in 0..cost.colorless {
        symbols.push(terms::ManaSymbol::Colorless);
    }
    symbols
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::printed_symbols;

    #[test]
    fn test_usage() {
        assert_eq!(
            printed_symbols(&cost![1, G]),
            vec![terms::ManaSymbol::Generic(1), terms::ManaSymbol::Green]
        );
        assert_eq!(
            printed_symbols(&cost![2, C]),
            vec![terms::ManaSymbol::Generic(2), terms::ManaSymbol::Colorless]
        );
        assert_eq!(
            printed_symbols(&logic::Cost::default().with_variable().with_variable()),
            vec![
                terms::ManaSymbol::Variable(terms::VariableName::X),
                terms::ManaSymbol::Variable(terms::VariableName::X)
            ]
        );
        assert_eq!(
            printed_symbols(&logic::Cost::default().with_phyrexian(terms::Color::Red)),
            vec![terms::ManaSymbol::Phyrexian(terms::Color::Red)]
        );
        assert_eq!(printed_symbols(&logic::Cost::default()), Vec::new());
        assert_eq!(
            printed_symbols(
                &logic::Cost {
                    generic: 2,
                    green: 1,
                    blue: 1,
                    ..logic::Cost::default()
                }
                .with_phyrexian_hybrid(terms::Color::Green, terms::Color::Blue)
            ),
            vec![
                terms::ManaSymbol::Generic(2),
                terms::ManaSymbol::Blue,
                terms::ManaSymbol::Green,
                terms::ManaSymbol::PhyrexianHybrid(terms::Color::Blue, terms::Color::Green),
            ],
            "107.4f: Tamiyo's cost prints its hybrid Phyrexian symbol"
        );
        assert_eq!(
            printed_symbols(
                &logic::Cost {
                    generic: 1,
                    ..logic::Cost::default()
                }
                .with_hybrid(terms::Color::Green, terms::Color::White)
                .with_hybrid(terms::Color::Green, terms::Color::White)
            ),
            vec![
                terms::ManaSymbol::Generic(1),
                terms::ManaSymbol::Hybrid(terms::Color::White, terms::Color::Green),
                terms::ManaSymbol::Hybrid(terms::Color::White, terms::Color::Green),
            ],
            "107.4e: Kaheera's cost prints its two {{G/W}} symbols"
        );
    }
}
