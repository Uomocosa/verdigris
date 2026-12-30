use bevy::prelude::Entity;

use crate::terms;

/// 115.1.
///
/// Some spells and abilities require their controller to choose one or more targets for them.
/// The targets are object(s) and/or player(s) the spell or ability will affect. These
/// targets are declared as part of the process of putting the spell or ability on the stack.
/// The targets can’t be changed except by another spell or ability that explicitly says it
/// can do so.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum ObjectOrPlayer {
    Object(
        #[serde(
            serialize_with = "crate::terms::serialize_entity::serialize_entity",
            deserialize_with = "crate::terms::deserialize_entity::deserialize_entity"
        )]
        Entity,
    ),
    Player(terms::PlayerId),
}

impl ObjectOrPlayer {
    #[must_use]
    pub fn entity(&self) -> Entity {
        match self {
            Self::Object(entity) => *entity,
            Self::Player(player) => **player,
        }
    }

    #[must_use]
    pub const fn player(&self) -> Option<terms::PlayerId> {
        match self {
            Self::Object(_) => None,
            Self::Player(player) => Some(*player),
        }
    }
}
