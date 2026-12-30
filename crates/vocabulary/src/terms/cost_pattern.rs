use atomic_delegate_macros::atomic_delegates;

use crate::events;
use crate::logic::event::Event;
use crate::terms;

/// 601.2f, 602.2b. The event or events a cost change targets, with an optional origin
/// zone for the cast.
///
/// `cast()` and `activate()` combine with `|` ("to cast or activate"); `&` never
/// unions events here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct CostPattern {
    pub events: terms::CostEvents,
    pub from: Option<terms::OriginZone>,
}

impl CostPattern {
    /// Narrow the cast to spells cast from a zone (601.2a), or anywhere other than it:
    /// `cast().from(GRAVEYARD)`, `cast().from(!HAND)`.
    ///
    /// # Panics
    ///
    /// Panics when the pattern does not include casting: only a cast names an origin zone.
    #[must_use]
    pub fn from(self, zone: impl Into<terms::OriginZone>) -> Self {
        assert!(
            self.events.covers(events::Cast::ID),
            "only a pattern that casts names an origin zone"
        );
        Self {
            from: Some(zone.into()),
            ..self
        }
    }
}

#[atomic_delegates]
impl std::ops::BitOr for CostPattern {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {}
}
