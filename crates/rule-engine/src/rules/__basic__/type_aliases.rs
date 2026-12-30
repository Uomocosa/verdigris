use bevy::prelude::{Entity, EntityRef};

pub type HasComponent = fn(&EntityRef<'_>) -> bool;
pub type ComponentTargets = fn(&EntityRef<'_>) -> Option<Vec<Entity>>;
