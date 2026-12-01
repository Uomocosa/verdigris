use crate::logic::dealt::Dealt;
use crate::terms;

use derive_more::{Deref, From};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref, From)]
pub struct DamageFilter(pub bool);

pub const DAMAGE: DamageFilter = DamageFilter(false);
pub const COMBAT_DAMAGE: DamageFilter = DamageFilter(true);

#[rustfmt::skip]
impl Dealt for DamageFilter {
    type Builder = terms::DealsDamage;

    fn build(self) -> Self::Builder { terms::DealsDamage::from(*self) }
}
