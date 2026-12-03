use bevy::prelude::{Entity, Resource};

use crate::players;

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResolutionMayState {
    pub pending: Option<Entity>,
    pub chooser: Option<players::PlayerId>,
    pub decision: Option<bool>,
}
