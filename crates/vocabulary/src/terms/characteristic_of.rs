use crate::logic;
use crate::terms;

/// 109.3.
///
/// An object’s characteristics are name, mana cost, color, color indicator, card type, subtype,
/// supertype, rules text, abilities, power, toughness, loyalty, defense, hand modifier, and life
/// modifier. Objects can have some or all of these characteristics. Any other information about an
/// object isn’t a characteristic. For example, characteristics don’t include whether a permanent is
/// tapped, a spell’s target, an object’s owner or controller, what an Aura enchants, and so on.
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
