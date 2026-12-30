use bevy::prelude::Component;

use crate::cards;
use magic_vocabulary::terms;

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct CastWithAdditionalCosts {
    pub paid: Vec<(terms::KeywordId, u32)>,
    pub mana: cards::Mana,
    pub parts: Vec<terms::CostPart>,
    pub part_costs: Vec<(terms::KeywordId, u32)>,
    pub pending: Vec<terms::ActionCost>,
}

impl CastWithAdditionalCosts {
    #[must_use]
    pub fn times_paid(&self, id: terms::KeywordId, instance: u32) -> u32 {
        let count = if instance == terms::ANY_INSTANCE {
            self.paid.iter().filter(|&(paid_id, _instance)| *paid_id == id).count()
        } else {
            self.paid.iter().filter(|paid| **paid == (id, instance)).count()
        };
        u32::try_from(count).unwrap_or_default()
    }
}
