use bevy::prelude::Entity;
use derive_more::{Deref, From};

/// The entity that stands for a card in the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deref, From)]
pub struct CardId(pub Entity);
