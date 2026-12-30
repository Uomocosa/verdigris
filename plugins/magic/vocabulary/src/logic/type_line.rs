use std::fmt;

use atomic_delegate_macros::atomic_delegate;

use atomic_delegate_macros::atomic_delegates;

use crate::CREATURE_TYPES;
use crate::logic;
use crate::terms;

/// 205.1.
///
/// The type line is printed directly below the illustration. It contains the card’s card type(s).
/// It also contains the card’s subtype(s) and supertype(s), if applicable.
///
/// # Notes
///
/// `becomes(ISLAND)` on a land keeps its old land types: `becomes_retention` below keeps
/// every prior subtype when the new line names no creature type, where 205.1a ("the new
/// subtype(s) replaces any existing subtypes from the appropriate set") and 305.7 ("the
/// land no longer has its old land type") would replace the old land types. No card in
/// the pool sets a land's subtype to a basic land type this way (grep for
/// `becomes(.*(ISLAND|FOREST|MOUNTAIN|SWAMP|PLAINS))` in `testing/` and `keywords/`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize)]
pub struct TypeLine {
    pub supertypes: Vec<terms::Supertype>,
    pub types: Vec<terms::CardType>,
    pub subtypes: Vec<terms::SubtypeId>,
}

#[rustfmt::skip]
impl TypeLine {
    pub fn land_types(&self) -> impl Iterator<Item = logic::LandType> + '_ { self.subtypes.iter().copied().filter_map(logic::LandType::from_subtype) }
}

impl TypeLine {
    /// 205.1b Some effects change an object’s card type, supertype, or subtype but specify
    /// that the object retains a prior card type, supertype, or subtype. In such cases, all
    /// the object’s prior card types, supertypes, and subtypes are retained. This rule
    /// applies to effects that use phrases such as “in addition to its other types” or that
    /// state that something is “still a [type, supertype, or subtype].” Some effects state
    /// that an object becomes an “artifact creature”; these effects also allow the object to
    /// retain all of its prior card types and subtypes. Some effects state that an object
    /// becomes a “[creature type or types] artifact creature”; these effects also allow the
    /// object to retain all of its prior card types and subtypes other than creature types,
    /// but replace any existing creature types.
    ///
    /// A creature type named in the line replaces the object's existing creature types; no
    /// creature type named keeps every prior type, supertype and subtype.
    #[must_use]
    pub fn becomes_retention(&self) -> terms::BecomeTypesRetention {
        if self.subtypes.iter().any(|subtype| CREATURE_TYPES.contains(subtype)) {
            terms::BecomeTypesRetention::ReplaceCreatureSubtypes
        } else {
            terms::BecomeTypesRetention::RetainAll
        }
    }
}

#[atomic_delegates]
impl TypeLine {
    fn joined(self, other: TypeLine) -> TypeLine {}
}

impl From<terms::CardType> for TypeLine {
    fn from(card_type: terms::CardType) -> Self {
        Self {
            supertypes: Vec::new(),
            types: vec![card_type],
            subtypes: Vec::new(),
        }
    }
}

impl From<terms::SubtypeId> for TypeLine {
    fn from(subtype: terms::SubtypeId) -> Self {
        Self {
            supertypes: Vec::new(),
            types: Vec::new(),
            subtypes: vec![subtype],
        }
    }
}

impl From<terms::Supertype> for TypeLine {
    fn from(supertype: terms::Supertype) -> Self {
        Self {
            supertypes: vec![supertype],
            types: Vec::new(),
            subtypes: Vec::new(),
        }
    }
}

/// `ARTIFACT & CREATURE`, `ELEMENTAL & CREATURE`, `Legendary & ELEMENTAL & CREATURE`: `&`
/// between card types, subtypes and supertypes builds one type line (205.1).
#[rustfmt::skip]
impl std::ops::BitAnd for TypeLine {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self {
        self.joined(rhs)
    }
}

macro_rules! type_line_bitand {
    ($left:ty, $right:ty) => {
        impl std::ops::BitAnd<$right> for $left {
            type Output = TypeLine;

            fn bitand(self, rhs: $right) -> TypeLine {
                TypeLine::from(self).joined(TypeLine::from(rhs))
            }
        }
    };
}

type_line_bitand!(TypeLine, terms::CardType);
type_line_bitand!(TypeLine, terms::SubtypeId);
type_line_bitand!(TypeLine, terms::Supertype);
type_line_bitand!(terms::CardType, TypeLine);
type_line_bitand!(terms::CardType, terms::CardType);
type_line_bitand!(terms::CardType, terms::SubtypeId);
type_line_bitand!(terms::CardType, terms::Supertype);
type_line_bitand!(terms::SubtypeId, TypeLine);
type_line_bitand!(terms::SubtypeId, terms::CardType);
type_line_bitand!(terms::SubtypeId, terms::SubtypeId);
type_line_bitand!(terms::SubtypeId, terms::Supertype);
type_line_bitand!(terms::Supertype, TypeLine);
type_line_bitand!(terms::Supertype, terms::CardType);
type_line_bitand!(terms::Supertype, terms::SubtypeId);
type_line_bitand!(terms::Supertype, terms::Supertype);

impl fmt::Display for TypeLine {
    #[atomic_delegate(TypeLine, Display)]
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {}
}

#[cfg(test)]
mod tests {
    use crate::ARTIFACT;
    use crate::CREATURE;
    use crate::ELEMENTAL;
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
        let line = ARTIFACT & CREATURE;
        assert_eq!(line.types, vec![ARTIFACT, CREATURE]);
        assert_eq!(
            line.becomes_retention(),
            terms::BecomeTypesRetention::RetainAll,
            "205.1b: no creature type named keeps all prior types"
        );
        let line = ELEMENTAL & CREATURE;
        assert_eq!(
            line.becomes_retention(),
            terms::BecomeTypesRetention::ReplaceCreatureSubtypes,
            "205.1b: a creature type named replaces existing creature types"
        );
        let line = terms::Supertype::Legendary & ELEMENTAL & CREATURE;
        assert_eq!(line.supertypes, vec![terms::Supertype::Legendary]);
        assert_eq!(line.subtypes, vec![ELEMENTAL]);
        assert_eq!(line.types, vec![CREATURE]);
    }

    #[test]
    fn display_prints_supertypes_types_and_subtypes() {
        let forest = TypeLine {
            supertypes: vec![terms::Supertype::Basic],
            types: vec![terms::CardType::Land],
            subtypes: vec![FOREST],
        };
        assert_eq!(forest.to_string(), "Basic Land — Forest");
        let bears = TypeLine {
            types: vec![terms::CardType::Creature],
            subtypes: vec![terms::SubtypeId("205.3m/bear")],
            ..TypeLine::default()
        };
        assert_eq!(bears.to_string(), "Creature — Bear");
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
