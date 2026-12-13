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

impl Continuous {
    /// A continuous effect on every object `all` matches, with no duration condition.
    #[must_use]
    pub fn new(all: &terms::All, modification: terms::Modification) -> Self {
        Self {
            filter: all.into(),
            modification,
            as_long_as: None,
        }
    }
}

#[atomic_delegates]
impl Continuous {
    #[must_use]
    pub fn as_long_as(self, condition: logic::Condition) -> Self {}
}
