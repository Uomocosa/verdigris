use bevy::prelude::Component;
use derive_more::Deref;

/// A player's current life total.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deref)]
pub struct Life(pub i32);
