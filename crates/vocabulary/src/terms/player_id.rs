use bevy::prelude::Entity;
use derive_more::Deref;

/// The entity that stands for a player in the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deref)]
pub struct PlayerId(pub Entity);
