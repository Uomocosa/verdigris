use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

/// A library, hand, or graveyard: the zone kinds each player owns (400.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct OwnedZoneName(terms::ZoneName);

impl OwnedZoneName {
    #[must_use]
    pub const fn new(name: terms::ZoneName) -> Self {
        Self(name)
    }
}

#[atomic_delegates]
impl OwnedZoneName {
    /// The zone named by card text; CR 400.3 decides the object's actual owner at rule time.
    #[must_use]
    pub fn of(self, player: impl Into<terms::Subject>) -> terms::Zone {}
}

// no test_usage necessary
