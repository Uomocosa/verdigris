use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// 109.3.
///
/// An object’s characteristics are name, mana cost, color, color indicator, card type, subtype,
/// supertype, rules text, abilities, power, toughness, loyalty, defense, hand modifier, and life
/// modifier. Objects can have some or all of these characteristics. Any other information about an
/// object isn’t a characteristic. For example, characteristics don’t include whether a permanent is
/// tapped, a spell’s target, an object’s owner or controller, what an Aura enchants, and so on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Characteristic {
    Power,
    Toughness,
    /// 202.3. The mana value of an object is a number equal to the total amount of mana in its
    /// mana cost, regardless of color.
    ManaValue,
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
