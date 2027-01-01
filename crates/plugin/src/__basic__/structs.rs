use bevy::prelude::Entity;

use magic_vocabulary::logic::EventById;
use magic_vocabulary::logic::Outcome;
use magic_vocabulary::terms;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingQuestion {
    pub id: terms::ChoiceId,
    pub player: terms::PlayerId,
    pub count: u32,
    pub among: Vec<Entity>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, derive_more::Deref)]
pub struct Waiting {
    pub questions: Vec<PendingQuestion>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GuestQuestion {
    pub id: terms::ChoiceId,
    pub player: u32,
    pub count: u32,
    pub among: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GuestAnswer {
    pub id: terms::ChoiceId,
    pub player: u32,
    pub among: Vec<u32>,
    pub chosen: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Call<G> {
    pub events: Vec<EventById>,
    pub game: G,
}

pub struct WholeGame;

pub struct AllEvents;

pub struct GameAndEvents;

pub struct Listed;

pub struct GameAndEvent;

#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Reply {
    pub outcome: Outcome,
    pub questions: Vec<GuestQuestion>,
}
