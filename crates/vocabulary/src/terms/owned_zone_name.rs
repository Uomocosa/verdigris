use crate::terms;
use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

/// A library, hand, or graveyard: the zone kinds each player owns (400.1).
///
/// ```
/// use vocabulary::{terms, HAND};
///
/// let hand = HAND.of(terms::arg_ref::OWNER);
/// assert!(matches!(hand, terms::Zone::Owned { .. }));
/// ```
///
/// Only the battlefield is entered under a player's control (110.2a), so an owned zone has no
/// `under` builder:
///
/// ```compile_fail
/// use vocabulary::{HAND, terms::arg_ref::YOU};
///
/// let _ = HAND.under(YOU);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref, serde::Serialize, serde::Deserialize)]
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
