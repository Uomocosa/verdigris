use crate::terms;
use bevy::prelude::Entity;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReplacementInstance {
    pub source: Entity,
    pub change: terms::RuleChange,
}
