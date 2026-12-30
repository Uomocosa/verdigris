use bevy::prelude::Entity;

use crate::players;
use crate::turns;

#[derive(Debug, Clone)]
pub struct PendingAttack {
    pub attacker: Entity,
    pub defending: players::PlayerId,
    pub cost: turns::PendingCost,
}
