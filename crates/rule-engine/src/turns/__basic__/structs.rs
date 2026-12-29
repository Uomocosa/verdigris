use bevy::prelude::Entity;

use crate::players;
use vocabulary::logic::{Effect, Mana};

#[derive(Debug, Clone)]
pub struct PendingAttackCost {
    pub attacker: Entity,
    pub defending: players::PlayerId,
    pub player: players::PlayerId,
    pub costs: Vec<Effect>,
    pub locked_mana: Option<Mana>,
    pub pending_discards: u32,
}
