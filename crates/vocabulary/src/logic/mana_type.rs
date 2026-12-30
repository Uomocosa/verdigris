use crate::terms;

/// A colour, or colourless, as produced by a mana ability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ManaType {
    Color(terms::Color),
    Colorless,
}

impl From<terms::Color> for ManaType {
    fn from(color: terms::Color) -> Self {
        Self::Color(color)
    }
}

impl ManaType {
    #[must_use]
    pub const fn mana_symbol(self) -> terms::ManaSymbol {
        match self {
            Self::Color(terms::Color::White) => terms::ManaSymbol::White,
            Self::Color(terms::Color::Blue) => terms::ManaSymbol::Blue,
            Self::Color(terms::Color::Black) => terms::ManaSymbol::Black,
            Self::Color(terms::Color::Red) => terms::ManaSymbol::Red,
            Self::Color(terms::Color::Green) => terms::ManaSymbol::Green,
            Self::Colorless => terms::ManaSymbol::Colorless,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::ManaType;

    #[test]
    fn test_usage() {
        let green = ManaType::from(terms::Color::Green);
        assert_eq!(green, ManaType::Color(terms::Color::Green));
        assert_eq!(green.mana_symbol(), terms::ManaSymbol::Green);
        assert_eq!(
            ManaType::Colorless.mana_symbol(),
            terms::ManaSymbol::Colorless
        );
    }
}
