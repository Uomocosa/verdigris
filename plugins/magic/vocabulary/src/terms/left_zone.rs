use bevy::prelude::{Component, Entity};
use derive_more::Deref;

/// The zone an object has left.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct LeftZone(pub Entity);
