use bevy::prelude::Component;

use crate::cards;
use vocabulary::terms;

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct CastWithAdditionalCosts {
    pub paid: Vec<terms::KeywordId>,
    pub mana: cards::Cost,
    pub parts: Vec<terms::CastCostPart>,
    pub pending: Vec<terms::AdditionalCost>,
}

#[rustfmt::skip]
impl CastWithAdditionalCosts {
    #[must_use] pub fn times_paid(&self, id: terms::KeywordId) -> u32 { u32::try_from(self.paid.iter().filter(|paid| **paid == id).count()).unwrap_or_default() }
}
