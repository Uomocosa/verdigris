use bevy::prelude::Component;
use derive_more::Deref;

/// The game generation a component value comes from.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct WorldSince(pub u64);
