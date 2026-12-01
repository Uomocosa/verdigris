use crate::logic;
use crate::terms;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CharacteristicOf {
    pub characteristic: terms::Characteristic,
    pub subject: terms::Subject,
}

#[rustfmt::skip]
impl CharacteristicOf {
    #[must_use]
    pub fn is(self, comparison: logic::Comparison) -> logic::Condition {
        logic::Condition::Characteristic(self.characteristic, comparison).of(self.subject)
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use crate::THIS;

    use super::CharacteristicOf;

    #[test]
    fn test_usage() {
        assert_eq!(
            card_text::power().of(THIS).is(terms::Value(3).or_more()),
            logic::Condition::Characteristic(
                terms::Characteristic::Power,
                logic::Comparison::OrMore(3),
            )
            .of(THIS),
        );
        assert_eq!(
            CharacteristicOf {
                characteristic: terms::Characteristic::Toughness,
                subject: THIS.into(),
            }
            .is(terms::Value(2).or_less()),
            logic::Condition::Characteristic(
                terms::Characteristic::Toughness,
                logic::Comparison::OrLess(2),
            )
            .of(THIS),
        );
    }
}
