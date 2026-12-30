use crate::logic;
use crate::terms;

/// What a count counts: the objects or players named by an event argument, or the objects
/// matching a filter.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Count {
    Arg(terms::ArgId),
    Matching(logic::Filter),
}

#[rustfmt::skip]
impl From<terms::ArgId> for Count {
    fn from(id: terms::ArgId) -> Self { Self::Arg(id) }
}

#[rustfmt::skip]
impl From<logic::Filter> for Count {
    fn from(filter: logic::Filter) -> Self { Self::Matching(filter) }
}

#[rustfmt::skip]
impl From<logic::Players> for Count {
    fn from(players: logic::Players) -> Self { Self::from(logic::Filter::from(players)) }
}

impl Count {
    #[must_use]
    pub fn is(self, comparison: logic::Comparison) -> logic::Condition {
        match self {
            Self::Arg(id) => logic::Condition::Count(id, comparison),
            Self::Matching(filter) => {
                logic::Condition::CountOf(Box::new((*filter).clone()), comparison)
            }
        }
    }
}
