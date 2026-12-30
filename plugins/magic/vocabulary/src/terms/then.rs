use crate::logic;
use atomic_delegate_macros::atomic_delegates;

/// The effects that follow an effect in card text. This is the one representation used by both
/// resolution (608.2) and hook / replacement follow-ups.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Then {
    Effects(Vec<logic::Effect>),
}

/// A `Then` may also be written bare after “instead” (`Would::instead`, as `may(..)`
/// builds): it ignores the replaced event’s roles and is itself.
#[rustfmt::skip]
impl<H> FnOnce<(H,)> for Then {
    type Output = Self;

    extern "rust-call" fn call_once(self, _roles: (H,)) -> Self {
        self
    }
}

impl From<Vec<logic::Effect>> for Then {
    fn from(effects: Vec<logic::Effect>) -> Self {
        Self::Effects(effects)
    }
}

impl From<logic::Effect> for Then {
    fn from(effect: logic::Effect) -> Self {
        Self::Effects(vec![effect])
    }
}

#[atomic_delegates]
impl Then {
    /// The effects with the optional marker cleared, if every effect is a may effect.
    /// 616.1e: the affected player may decline it, and the event then happens (614.6).
    #[must_use]
    pub fn optional(self) -> Option<Self> {}

    /// Splits a `Then` holding may effects: the accepted branch has every may marker
    /// cleared, and the declined branch keeps only the mandatory effects (empty when
    /// every effect is a may effect, so the event itself happens instead).
    #[must_use]
    pub fn split_may(self) -> Option<(Self, Self)> {}
}
