use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlayerQuantity {
    Life,
    Counters(terms::CounterId),
    CardsInHand,
    CardsInLibrary,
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

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use crate::POISON;

    use super::PlayerQuantity;

    #[test]
    fn test_usage() {
        assert_eq!(
            card_text::life().is(terms::Value(20).or_more()),
            logic::Condition::PlayerValue(PlayerQuantity::Life, logic::Comparison::OrMore(20))
        );
        assert_eq!(
            card_text::counters(POISON).is(terms::Value(0).or_less()),
            logic::Condition::PlayerValue(
                PlayerQuantity::Counters(POISON),
                logic::Comparison::OrLess(0),
            )
        );
        assert_eq!(
            PlayerQuantity::CardsInHand.is(card_text::exactly(0)),
            logic::Condition::PlayerValue(
                PlayerQuantity::CardsInHand,
                logic::Comparison::Exactly(0),
            )
        );
    }
}
