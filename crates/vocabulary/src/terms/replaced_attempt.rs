use crate::terms;
use bevy::prelude::Message;

use crate::logic::event::Event;

#[derive(Message, Clone, Debug)]
pub struct ReplacedAttempt<E: Event> {
    pub event: E,
    pub applied: Vec<terms::ReplacementInstance>,
}
