use bevy::ecs::change_detection::Tick;
use bevy::prelude::Entity;

use crate::players;
use crate::sdk;
use crate::zones;
use derive_more::Deref;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZoneDest {
    pub kind: zones::ZoneName,
    pub owner: sdk::ZoneOwner,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingQuestion {
    pub player: players::PlayerId,
    pub count: u32,
    pub among: Vec<Entity>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupsQuestion {
    pub count: u32,
    pub groups: Vec<Vec<Entity>>,
}

pub struct Seen {
    pub run: Tick,
    pub from: usize,
    pub to: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Deref)]
pub struct Waiting {
    pub questions: Vec<sdk::PendingQuestion>,
}
