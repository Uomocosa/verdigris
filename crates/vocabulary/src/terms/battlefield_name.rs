use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

/// The battlefield: a shared zone entered under a player's control (110.2a, 610.3c).
///
/// ```
/// use vocabulary::{terms, BATTLEFIELD};
///
/// let battlefield = BATTLEFIELD.under(terms::arg_ref::YOU);
/// assert!(matches!(battlefield, terms::Zone::Battlefield { .. }));
/// ```
///
/// The battlefield is shared, so it takes `under`, never `of` (400.1):
///
/// ```compile_fail
/// use vocabulary::{BATTLEFIELD, YOU};
///
/// let _ = BATTLEFIELD.of(YOU);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref, serde::Serialize, serde::Deserialize)]
pub struct BattlefieldName(terms::ZoneName);

impl BattlefieldName {
    #[must_use]
    pub const fn new(name: terms::ZoneName) -> Self {
        Self(name)
    }
}

#[atomic_delegates]
impl BattlefieldName {
    #[must_use]
    pub fn under(self, controller: impl Into<terms::ArgRef>) -> terms::Zone {}
}

// no test_usage necessary
