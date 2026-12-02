use crate::logic;
use derive_more::Deref;

/// A number written in card text, used in a comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct Value(pub i32);

impl Value {
    #[must_use]
    pub const fn or_more(self) -> logic::Comparison {
        let Self(inner) = self;
        logic::Comparison::OrMore(inner)
    }

    #[must_use]
    pub const fn or_less(self) -> logic::Comparison {
        let Self(inner) = self;
        logic::Comparison::OrLess(inner)
    }
}
