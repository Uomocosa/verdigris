use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// A zone together with the player whose zone it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZoneRef {
    pub zone: terms::Zone,
    pub of: logic::Players,
}

#[atomic_delegates]
impl From<terms::Zone> for ZoneRef {
    fn from(zone: terms::Zone) -> Self {}
}

#[atomic_delegates]
impl ZoneRef {
    #[must_use]
    pub fn of(self, player: impl Into<logic::Players>) -> Self {}
}
