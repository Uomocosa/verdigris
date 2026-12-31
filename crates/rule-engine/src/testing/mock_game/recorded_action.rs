use bevy::prelude::Entity;

use crate::actions;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedAction {
    pub player: Entity,
    pub action: actions::Action,
}
