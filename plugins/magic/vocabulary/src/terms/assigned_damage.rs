use bevy::prelude::Entity;

/// 510.1a
///
/// Each attacking creature and each blocking creature assigns combat damage equal to its power.
/// Creatures that would assign 0 or less damage this way don’t assign combat damage at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssignedDamage {
    pub source: Entity,
    pub target: Entity,
    pub amount: u32,
}
