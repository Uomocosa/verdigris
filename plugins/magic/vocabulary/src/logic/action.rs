use bevy::prelude::Entity;

use crate::logic;
use crate::terms;

/// One thing a rule's [`logic::Outcome`] does. The engine carries these out; a plugin
/// names them with the same words it writes on a card.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Action {
    /// `put(objects).into(zone)`: move these objects into this zone (701.17a, 704.5f).
    Put {
        objects: logic::PutObjects,
        zone: terms::Zone,
    },
    /// An event named by its id, announced as an attempt (104.3, 119.3): losing
    /// life and losing the game are events by id, not actions built into the engine.
    Event { event: logic::EventById },
    /// A number on an object or player changes by `delta` (119.3: `player.life().decrease(..)`).
    ChangeNumber {
        #[serde(
            serialize_with = "crate::terms::serialize_entity::serialize_entity",
            deserialize_with = "crate::terms::deserialize_entity::deserialize_entity"
        )]
        subject: Entity,
        number: terms::ComponentId,
        delta: i32,
    },
    /// An object or player is given or taken a state (701.26b: an untapped
    /// permanent `becomes(!tapped())`).
    Becomes {
        #[serde(
            serialize_with = "crate::terms::serialize_entity::serialize_entity",
            deserialize_with = "crate::terms::deserialize_entity::deserialize_entity"
        )]
        subject: Entity,
        state: terms::ComponentId,
        held: bool,
    },
}

impl Action {
    /// 104.3: this player loses the game, as an event by id.
    #[must_use]
    pub fn lose_game(player: terms::PlayerId) -> Self {
        Self::Event {
            event: logic::EventById::lose_game(player),
        }
    }

    /// 119.3: this player loses this much life, as an event by id.
    #[must_use]
    pub fn lose_life(player: terms::PlayerId, amount: u32) -> Self {
        Self::Event {
            event: logic::EventById::lose_life(player, amount),
        }
    }

    /// This subject is given (`held`) or taken (`!held`) the named state.
    #[must_use]
    pub const fn becomes(subject: Entity, state: terms::ComponentId, held: bool) -> Self {
        Self::Becomes {
            subject,
            state,
            held,
        }
    }

    /// This subject's named number changes by `delta`.
    #[must_use]
    pub const fn change_number(subject: Entity, number: terms::ComponentId, delta: i32) -> Self {
        Self::ChangeNumber {
            subject,
            number,
            delta,
        }
    }
}
