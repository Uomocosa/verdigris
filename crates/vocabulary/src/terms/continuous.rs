use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// A continuous effect with its filter, modification and duration.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Continuous {
    pub filter: logic::Filter,
    pub modification: terms::Modification,
    pub as_long_as: Option<logic::Condition>,
}

#[atomic_delegates]
impl Continuous {
    #[must_use]
    pub fn as_long_as(self, condition: logic::Condition) -> Self {}
}
