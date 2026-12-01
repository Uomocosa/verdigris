use bevy::prelude::Entity;
use derive_more::{Deref, From};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deref, From)]
pub struct CardId(pub Entity);
