use crate::FOREST;
use crate::ISLAND;
use crate::MOUNTAIN;
use crate::PLAINS;
use crate::SWAMP;
use crate::terms;

/// A basic land subtype a land card can have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LandType {
    Plains,
    Island,
    Swamp,
    Mountain,
    Forest,
}

impl LandType {
    #[must_use]
    pub fn from_subtype(id: terms::SubtypeId) -> Option<Self> {
        match id {
            PLAINS => Some(Self::Plains),
            ISLAND => Some(Self::Island),
            SWAMP => Some(Self::Swamp),
            MOUNTAIN => Some(Self::Mountain),
            FOREST => Some(Self::Forest),
            _ => None,
        }
    }

    #[must_use]
    pub const fn subtype(self) -> terms::SubtypeId {
        match self {
            Self::Plains => PLAINS,
            Self::Island => ISLAND,
            Self::Swamp => SWAMP,
            Self::Mountain => MOUNTAIN,
            Self::Forest => FOREST,
        }
    }

    #[must_use]
    pub const fn color(self) -> terms::Color {
        match self {
            Self::Plains => terms::Color::White,
            Self::Island => terms::Color::Blue,
            Self::Swamp => terms::Color::Black,
            Self::Mountain => terms::Color::Red,
            Self::Forest => terms::Color::Green,
        }
    }

    #[must_use]
    pub const fn mana_symbol(self) -> terms::ManaSymbol {
        match self {
            Self::Plains => terms::ManaSymbol::White,
            Self::Island => terms::ManaSymbol::Blue,
            Self::Swamp => terms::ManaSymbol::Black,
            Self::Mountain => terms::ManaSymbol::Red,
            Self::Forest => terms::ManaSymbol::Green,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::LandType;

    #[test]
    fn test_usage() {
        let symbols = [
            (LandType::Plains, terms::ManaSymbol::White),
            (LandType::Island, terms::ManaSymbol::Blue),
            (LandType::Swamp, terms::ManaSymbol::Black),
            (LandType::Mountain, terms::ManaSymbol::Red),
            (LandType::Forest, terms::ManaSymbol::Green),
        ];

        for (land_type, symbol) in symbols {
            assert_eq!(land_type.mana_symbol(), symbol);
        }

        let colors = [
            (LandType::Plains, terms::Color::White),
            (LandType::Island, terms::Color::Blue),
            (LandType::Swamp, terms::Color::Black),
            (LandType::Mountain, terms::Color::Red),
            (LandType::Forest, terms::Color::Green),
        ];

        for (land_type, color) in colors {
            assert_eq!(land_type.color(), color);
        }
    }
}
