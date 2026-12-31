use bevy::prelude::Entity;

use crate::players;

pub struct StoredAnswer {
    pub id: magic_vocabulary::terms::ChoiceId,
    pub player: players::PlayerId,
    pub among: Vec<Entity>,
    pub chosen: Entity,
}
