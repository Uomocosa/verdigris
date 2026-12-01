use crate::logic;
use crate::terms;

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

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use crate::YOU;

    #[test]
    fn test_usage() {
        assert_eq!(
            card_text::life().of(YOU).is(terms::Value(40).or_more()),
            logic::Condition::PlayerValue(
                terms::PlayerQuantity::Life,
                logic::Comparison::OrMore(40),
            )
            .of(YOU),
        );
    }
}
