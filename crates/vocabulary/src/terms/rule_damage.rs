use crate::logic::dealt::Dealt;
use crate::terms::effect_deals_damage;
use derive_more::{Deref, From};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref, From)]
pub struct Damage(pub u32);

#[rustfmt::skip]
impl Dealt for Damage {
    type Builder = effect_deals_damage::DealsDamage;

    fn build(self) -> Self::Builder { effect_deals_damage::DealsDamage::from(*self) }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic::dealt::Dealt;

    use crate::terms::effect_deals_damage;

    use super::Damage;

    #[test]
    fn test_usage() {
        assert_eq!(card_text::damage(3), Damage(3));
        assert_eq!(Damage::from(3u32), Damage(3));
        assert_eq!(
            card_text::damage(3).build(),
            effect_deals_damage::DealsDamage::from(3u32)
        );
    }
}
