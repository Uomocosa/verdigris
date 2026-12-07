use bevy::ecs::message::MessageCursor;
use bevy::prelude::{Entity, Resource};

use crate::players;
use crate::stack;

#[derive(Resource, Debug, Clone, Default)]
pub struct ResolutionMayState {
    pub pending: Option<Entity>,
    pub chooser: Option<players::PlayerId>,
    pub decision: Option<bool>,
    pub resolutions_read: MessageCursor<stack::Resolution>,
}
