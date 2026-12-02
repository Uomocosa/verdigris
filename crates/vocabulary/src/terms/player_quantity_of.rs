use crate::logic;
use crate::terms;

/// A quantity belonging to a particular player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlayerQuantityOf {
    pub quantity: terms::PlayerQuantity,
    pub player: terms::Subject,
}

#[rustfmt::skip]
impl PlayerQuantityOf {
    #[must_use]
    pub fn is(self, comparison: logic::Comparison) -> logic::Condition {
        logic::Condition::PlayerValue(self.quantity, comparison).of(self.player)
    }
}
