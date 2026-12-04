use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

/// The battlefield: a shared zone entered under a player's control (110.2a, 610.3c).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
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
