use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// A named rule statement with a condition and an optional waiver.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Statement<Id> {
    pub id: Id,
    pub condition: logic::Condition,
    pub unwaivable: bool,
}

#[atomic_delegates]
impl Statement<terms::DefinitionId> {
    #[must_use]
    pub fn lethal_damage() -> Self {}
}

#[atomic_delegates]
impl<Id> Statement<Id> {
    #[must_use]
    pub fn unwaivable(self) -> Self {}
}
