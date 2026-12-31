use serde::{Deserialize, Serialize};
use verdigris_rule_engine::cards;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ManaCostSymbol {
    White,
    Blue,
    Black,
    Red,
    Green,
    Colorless,
    Generic(u32),
    Variable(String),
    Snow,
    Hybrid(cards::Color, cards::Color),
    TwoHybrid(cards::Color),
    ColorlessHybrid(cards::Color),
    Phyrexian(cards::Color),
    PhyrexianHybrid(cards::Color, cards::Color),
    Half(Option<cards::Color>),
    Infinity,
}

impl From<cards::ManaSymbol> for ManaCostSymbol {
    fn from(symbol: cards::ManaSymbol) -> Self {
        match symbol {
            cards::ManaSymbol::White => Self::White,
            cards::ManaSymbol::Blue => Self::Blue,
            cards::ManaSymbol::Black => Self::Black,
            cards::ManaSymbol::Red => Self::Red,
            cards::ManaSymbol::Green => Self::Green,
            cards::ManaSymbol::Colorless => Self::Colorless,
            cards::ManaSymbol::Generic(amount) => Self::Generic(amount),
            cards::ManaSymbol::Variable(name) => Self::Variable(format!("{name:?}")),
            cards::ManaSymbol::Snow => Self::Snow,
            cards::ManaSymbol::Hybrid(one, other) => Self::Hybrid(one, other),
            cards::ManaSymbol::TwoHybrid(color) => Self::TwoHybrid(color),
            cards::ManaSymbol::ColorlessHybrid(color) => Self::ColorlessHybrid(color),
            cards::ManaSymbol::Phyrexian(color) => Self::Phyrexian(color),
            cards::ManaSymbol::PhyrexianHybrid(one, other) => Self::PhyrexianHybrid(one, other),
            cards::ManaSymbol::Half(color) => Self::Half(color),
            cards::ManaSymbol::Infinity => Self::Infinity,
        }
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards;

    use super::ManaCostSymbol;

    #[test]
    fn test_usage() {
        assert_eq!(
            ManaCostSymbol::from(cards::ManaSymbol::Generic(2)),
            ManaCostSymbol::Generic(2)
        );
        assert_eq!(
            ManaCostSymbol::from(cards::ManaSymbol::Hybrid(
                cards::Color::Red,
                cards::Color::Green
            )),
            ManaCostSymbol::Hybrid(cards::Color::Red, cards::Color::Green)
        );
        assert_eq!(
            ManaCostSymbol::from(cards::ManaSymbol::Green),
            ManaCostSymbol::Green
        );
    }
}
