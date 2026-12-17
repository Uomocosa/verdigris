use bevy::prelude::Entity;

use crate::players;
use crate::rules;

pub type SubjectCase = (Entity, players::PlayerId, bool);

pub type ConditionRow = (&'static str, rules::Condition, Vec<SubjectCase>);

pub type ActivateCase = (Entity, players::PlayerId, u32, bool);

pub type ActivateConditionRow = (&'static str, rules::Condition, Vec<ActivateCase>);
