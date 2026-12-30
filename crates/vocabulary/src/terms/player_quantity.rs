use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// A numerical property of a player that a card can compare.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PlayerQuantity {
    Life,
    Counters(terms::CounterId),
    CardsInHand,
    CardsInLibrary,
    Speed,
}

#[rustfmt::skip]
impl PlayerQuantity {
    #[must_use]
    pub const fn is(self, comparison: logic::Comparison) -> logic::Condition {
        logic::Condition::PlayerValue(self, comparison)
    }
}

#[atomic_delegates]
impl PlayerQuantity {
    #[must_use]
    pub fn of(self, player: impl Into<terms::Subject>) -> terms::PlayerQuantityOf {}
}
