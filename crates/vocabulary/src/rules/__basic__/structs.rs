use bevy::prelude::Entity;

use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReplacementInstance {
    pub source: Entity,
    pub change: rules::RuleChange,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RuleChange {
    pub target: rules::Target,
    pub change: rules::Change,
}
