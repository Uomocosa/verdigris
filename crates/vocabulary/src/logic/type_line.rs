use crate::logic;
use crate::terms;

/// 205.1.
///
/// The type line is printed directly below the illustration. It contains the card’s card type(s).
/// It also contains the card’s subtype(s) and supertype(s), if applicable.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TypeLine {
    pub supertypes: Vec<terms::Supertype>,
    pub types: Vec<terms::CardType>,
    pub subtypes: Vec<terms::SubtypeId>,
}

#[rustfmt::skip]
impl TypeLine {
    pub fn land_types(&self) -> impl Iterator<Item = logic::LandType> + '_ { self.subtypes.iter().copied().filter_map(logic::LandType::from_subtype) }
}

#[cfg(test)]
mod tests {
    use crate::FOREST;
    use crate::ISLAND;
    use crate::PLAINS;
    use crate::logic;
    use crate::terms;

    use super::TypeLine;

    #[test]
    fn test_usage() {
        let type_line = TypeLine {
            supertypes: vec![terms::Supertype::Basic],
            types: vec![terms::CardType::Land],
            subtypes: vec![FOREST],
        };
        assert_eq!(type_line.supertypes, vec![terms::Supertype::Basic]);
        assert_eq!(type_line.types, vec![terms::CardType::Land]);
    }

    #[test]
    fn land_types_returns_the_basic_land_types() {
        let type_line = TypeLine {
            subtypes: vec![PLAINS, ISLAND],
            ..TypeLine::default()
        };
        assert_eq!(
            type_line.land_types().collect::<Vec<_>>(),
            vec![logic::LandType::Plains, logic::LandType::Island]
        );
    }
}
