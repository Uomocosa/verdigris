use crate::logic::dealt::Dealt;
use crate::terms;
use derive_more::{Deref, From};

/// 120.1.
///
/// Objects can deal damage to battles, creatures, planeswalkers, and players. This is generally
/// detrimental to the object or player that receives that damage. An object that deals damage is
/// the source of that damage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref, From)]
pub struct Damage(pub terms::Amount);

#[rustfmt::skip]
impl Dealt for Damage {
    type Builder = terms::effect_deals_damage::DealsDamage;

    fn build(self) -> Self::Builder { terms::effect_deals_damage::DealsDamage::from(*self) }
}
