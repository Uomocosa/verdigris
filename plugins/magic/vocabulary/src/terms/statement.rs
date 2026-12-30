use crate::logic;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use frogmyr::EngineError;
use frogmyr::Scope;
use frogmyr::traits::to_datalog::ToDatalog;

/// A named rule statement with a condition and an optional waiver.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Statement<Id> {
    pub id: Id,
    pub condition: logic::Condition,
    pub unwaivable: bool,
}

impl ToDatalog for Statement<logic::RestrictionId> {
    type Output = Vec<frogmyr::Rule>;

    #[atomic_delegate(Statement, ToDatalog)]
    fn to_datalog(&self, scope: &mut Scope) -> Result<Self::Output, EngineError> {}
}

#[atomic_delegates]
impl<Id> Statement<Id> {
    #[must_use]
    pub fn unwaivable(self) -> Self {}
}
