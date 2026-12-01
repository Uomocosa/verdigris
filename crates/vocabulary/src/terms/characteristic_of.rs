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
