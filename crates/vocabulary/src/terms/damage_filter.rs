use crate::logic::dealt::Dealt;
use crate::terms;

use derive_more::{Deref, From};

/// Whether damage must be combat damage to match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref, From)]
pub struct DamageFilter(pub bool);

/// Any damage, combat or not.
pub const DAMAGE: DamageFilter = DamageFilter(false);
/// Combat damage only.
pub const COMBAT_DAMAGE: DamageFilter = DamageFilter(true);

#[rustfmt::skip]
impl Dealt for DamageFilter {
    type Builder = terms::DealsDamage;

    fn build(self) -> Self::Builder { terms::DealsDamage::from(*self) }
}
