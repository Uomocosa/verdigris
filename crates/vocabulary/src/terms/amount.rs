use crate::logic;
use crate::terms;
use derive_more::From;

/// A quantity an effect applies now (608.2h).
///
/// It can be fixed, read from an event argument, read from an object's characteristic, counted
/// from objects matching a filter, or combined with saturating arithmetic.
#[derive(Debug, Clone, PartialEq, Eq, Hash, From)]
pub enum Amount {
    Fixed(u32),
    FromArg(terms::ArgId),
    Characteristic(terms::CharacteristicOf),
    /// The number of objects matching the filter, counted when the effect resolves.
    Count(Box<logic::Filter>),
    /// The quantity minus a fixed number, never below zero.
    Minus(Box<Self>, u32),
    /// A keyword amount multiplied by another quantity.
    Times(terms::KeywordAmount, Box<Self>),
}

impl From<terms::KeywordAmount> for Amount {
    fn from(amount: terms::KeywordAmount) -> Self {
        Self::Fixed(u32::try_from(*amount).unwrap_or_default())
    }
}

impl From<i32> for Amount {
    fn from(amount: i32) -> Self {
        Self::Fixed(u32::try_from(amount).unwrap_or_default())
    }
}

impl From<terms::Count> for Amount {
    fn from(count: terms::Count) -> Self {
        match count {
            terms::Count::Arg(id) => Self::FromArg(id),
            terms::Count::Matching(filter) => Self::Count(Box::new(filter)),
        }
    }
}
