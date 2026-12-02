use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Choice id for choosing the cards to discard (CR 701.9b).
pub const DISCARD: terms::ChoiceId = terms::ChoiceId("701.9b/discard");

/// The CR 701.9a discard game action.
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct Discard {
    #[arg]
    pub cards: Vec<Entity>,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Discard {
    const ID: terms::EventId = terms::EventId("701.9a/discard");
    const HOLDER: terms::ArgRef = Self::CARDS.owner();
}
