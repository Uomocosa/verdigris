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
