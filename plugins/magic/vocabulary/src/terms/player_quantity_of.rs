use crate::logic;
use crate::terms;

/// A quantity belonging to a particular player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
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

/// A player quantity in an amount slot: `counters(K).of(THIS)` (“gain life equal to the
/// number of charge counters on this permanent”, 608.2h) stays `Amount::Counters`, and
/// every other quantity (`life().of(YOU)`, `cards_in_hand().of(YOU)`,
/// `cards_in_library().of(YOU)`, `speed().of(YOU)`) is `Amount::OfPlayer`, read from the
/// game when the effect is applied (608.2h) and clamped at zero like any negative result
/// (107.1b). Conditions still use `.is(..)` for comparisons.
impl From<terms::PlayerQuantityOf> for terms::Amount {
    fn from(of: terms::PlayerQuantityOf) -> Self {
        match (of.quantity, of.player) {
            (terms::PlayerQuantity::Counters(kind), terms::Subject::One(player)) => {
                Self::Counters { kind, of: player }
            }
            _ => Self::OfPlayer(of),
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
        assert_eq!(
            terms::Amount::from(terms::PlayerQuantity::Life.of(crate::YOU)),
            terms::Amount::OfPlayer(terms::PlayerQuantity::Life.of(crate::YOU))
        );
    }
}
