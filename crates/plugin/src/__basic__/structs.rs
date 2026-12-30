use bevy::prelude::Entity;

use magic_vocabulary::logic::EventById;
use magic_vocabulary::logic::Outcome;
use magic_vocabulary::terms;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingQuestion {
    pub player: terms::PlayerId,
    pub count: u32,
    pub among: Vec<Entity>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub player: terms::PlayerId,
    pub chosen: Vec<Entity>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, derive_more::Deref)]
pub struct Waiting {
    pub questions: Vec<PendingQuestion>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Call {
    pub events: Vec<EventById>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Reply {
    pub outcome: Outcome,
    pub answers: Vec<Answer>,
}
