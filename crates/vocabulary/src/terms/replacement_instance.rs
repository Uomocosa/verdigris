use bevy::prelude::Entity;

use crate::terms::RuleChange;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReplacementInstance {
    pub source: Entity,
    pub change: RuleChange,
}
