use bevy::prelude::Message;

use crate::logic::event::Event;
use crate::terms::ReplacementInstance;

#[derive(Message, Clone, Debug)]
pub struct ReplacedAttempt<E: Event> {
    pub event: E,
    pub applied: Vec<ReplacementInstance>,
}
