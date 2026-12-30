use bevy::ecs::change_detection::Tick;
use bevy::prelude::Entity;

use crate::players;
use crate::sdk;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingQuestion {
    pub player: players::PlayerId,
    pub count: u32,
    pub among: Vec<Entity>,
}

pub struct Seen {
    pub run: Tick,
    pub from: usize,
    pub to: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, derive_more::Deref)]
pub struct Waiting {
    pub questions: Vec<sdk::PendingQuestion>,
}
