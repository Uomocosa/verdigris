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

#[derive(Debug, Clone, PartialEq, Eq, Default, derive_more::Deref)]
pub struct Waiting {
    pub questions: Vec<PendingQuestion>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GuestQuestion {
    pub player: u32,
    pub count: u32,
    pub among: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GuestAnswer {
    pub player: u32,
    pub among: Vec<u32>,
    pub chosen: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PlayerSnapshot {
    pub handle: u32,
    pub life: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Permanent {
    pub handle: u32,
    pub names: Vec<terms::CardName>,
    pub controller: u32,
    pub owner: u32,
    pub face_down: bool,
    pub types: Vec<terms::CardType>,
    pub supertypes: Vec<terms::Supertype>,
    pub subtypes: Vec<terms::SubtypeId>,
    pub colors: Vec<terms::Color>,
    pub keywords: Vec<terms::KeywordId>,
    pub power: Option<i32>,
    pub toughness: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Game {
    pub players: Vec<PlayerSnapshot>,
    pub active_player: Option<u32>,
    pub priority_holder: Option<u32>,
    pub step: Option<magic_vocabulary::logic::Step>,
    pub permanents: Vec<Permanent>,
    pub answers: Vec<GuestAnswer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Call {
    pub events: Vec<EventById>,
    pub game: Game,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Reply {
    pub outcome: Outcome,
    pub questions: Vec<GuestQuestion>,
}
