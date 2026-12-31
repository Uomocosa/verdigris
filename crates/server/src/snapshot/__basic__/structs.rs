use bevy::prelude::Entity;
use verdigris_rule_engine::actions;
use verdigris_rule_engine::cards;
use verdigris_rule_engine::turns;

use crate::{CardSnapshot, StackTarget};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StackSnapshot {
    pub entity: Entity,
    pub name: Option<String>,
    pub controller_seat: u32,
    pub card: Option<Entity>,
    pub targets: Vec<StackTarget>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardSnapshot {
    pub turn_number: u32,
    pub step: turns::Step,
    pub active_player: Entity,
    pub priority_player: Option<Entity>,
    pub players: [PlayerSnapshot; 2],
    pub pending_choice: Option<actions::Choice>,
    pub winner: Option<Entity>,
    pub is_game_over: bool,
    pub stack: Vec<StackSnapshot>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerSnapshot {
    pub id: Entity,
    pub life: i32,
    pub mana_pool: cards::ManaPool,
    pub hand: Vec<CardSnapshot>,
    pub library: Vec<CardSnapshot>,
    pub graveyard: Vec<CardSnapshot>,
    pub exile: Vec<CardSnapshot>,
    pub command_zone: Vec<CardSnapshot>,
    pub battlefield: Vec<CardSnapshot>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CounterSnapshot {
    pub label: String,
    pub amount: u32,
}
