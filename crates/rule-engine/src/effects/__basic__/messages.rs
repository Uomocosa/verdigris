use bevy::prelude::{Entity, Message};

use crate::cards;
use crate::effects;
use crate::keywords;
use crate::players;

#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PowerToughnessModified {
    pub target: Entity,
    pub power: i32,
    pub toughness: i32,
    pub duration: effects::Duration,
}

#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct KeywordGranted {
    pub target: Entity,
    pub keyword: keywords::Keyword,
}

#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LifeTotalSet {
    pub player: players::PlayerId,
    pub total: u32,
}

#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct ColorChanged {
    pub target: Entity,
    pub colors: Vec<cards::Color>,
}
