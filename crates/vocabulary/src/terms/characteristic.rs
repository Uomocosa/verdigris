use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Characteristic {
    Power,
    Toughness,
}

#[rustfmt::skip]
impl Characteristic {
    #[must_use]
    pub const fn is(self, comparison: logic::Comparison) -> logic::Condition {
        logic::Condition::Characteristic(self, comparison)
    }
}

#[atomic_delegates]
impl Characteristic {
    #[must_use]
    pub fn of(self, who: impl Into<terms::Subject>) -> terms::CharacteristicOf {}
}
