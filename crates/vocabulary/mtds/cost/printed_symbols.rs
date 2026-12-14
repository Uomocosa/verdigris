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
    for (count, color, plain) in [
        (cost.white, terms::Color::White, terms::ManaSymbol::White),
        (cost.blue, terms::Color::Blue, terms::ManaSymbol::Blue),
        (cost.black, terms::Color::Black, terms::ManaSymbol::Black),
        (cost.red, terms::Color::Red, terms::ManaSymbol::Red),
        (cost.green, terms::Color::Green, terms::ManaSymbol::Green),
    ] {
        let is_phyrexian = cost.phyrexian == Some(color);
        if is_phyrexian {
            symbols.push(terms::ManaSymbol::Phyrexian(color));
        }
        for _ in 0..count.saturating_sub(u8::from(is_phyrexian)) {
            symbols.push(plain);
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
    }
}
