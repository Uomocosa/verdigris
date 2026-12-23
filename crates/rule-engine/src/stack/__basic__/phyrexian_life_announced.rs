use bevy::prelude::Component;
use derive_more::Deref;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default, Deref)]
pub struct PhyrexianLifeAnnounced(pub u32);
