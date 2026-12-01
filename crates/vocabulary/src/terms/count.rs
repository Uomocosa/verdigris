use crate::logic;
use crate::terms;
use derive_more::Deref;

/// The number of objects or players named by an event argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct Count(pub terms::ArgId);

#[rustfmt::skip]
impl Count {
    #[must_use]
    pub fn is(self, comparison: logic::Comparison) -> logic::Condition {
        logic::Condition::Count(*self, comparison)
    }
}
