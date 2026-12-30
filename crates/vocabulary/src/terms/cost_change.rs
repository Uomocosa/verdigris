use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::terms;

/// 601.2f, 602.2b. A cost change that has not named its event yet.
///
/// The set is chosen by `.to(..)`, so a half-built cost change is not a `Continuous` and
/// cannot stand where an ability goes until the event is named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostChange {
    pub filter: logic::Filter,
    pub change: terms::Change,
}

#[atomic_delegates]
impl CostChange {
    /// Name the event or events this cost change applies to: "to cast", "to activate",
    /// or both (`cast() | activate()`); a cast may be narrowed by origin zone.
    #[must_use]
    pub fn to(&self, pattern: terms::CostPattern) -> terms::Continuous {}
}
