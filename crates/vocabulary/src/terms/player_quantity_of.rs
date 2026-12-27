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

/// `counters(K).of(THIS)` in an amount slot (“gain life equal to the number of charge
/// counters on this permanent”, 608.2h): the one player quantity that is also an
/// amount is counters on one object, which is `Amount::Counters`. Every other
/// quantity (`life().of(YOU)`) has no amount form and reads as zero, like a negative
/// fixed amount (107.1b); conditions use `.is(..)` for those.
impl From<terms::PlayerQuantityOf> for terms::Amount {
    fn from(of: terms::PlayerQuantityOf) -> Self {
        match (of.quantity, of.player) {
            (terms::PlayerQuantity::Counters(kind), terms::Subject::One(player)) => {
                Self::Counters { kind, of: player }
            }
            _ => Self::Fixed(0),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text::counters;
    use crate::terms;
    use crate::{CHARGE, THIS};

    #[test]
    fn test_usage() {
        assert_eq!(
            terms::Amount::from(counters(CHARGE).of(THIS)),
            terms::Amount::Counters {
                kind: CHARGE,
                of: THIS.into()
            }
        );
    }
}
