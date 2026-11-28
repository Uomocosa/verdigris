use bevy::prelude::Message;

use crate::rules;
use crate::rules::traits::event::Event;

#[derive(Message, Clone, Debug)]
pub struct ReplacedAttempt<E: Event> {
    pub event: E,
    pub applied: Vec<rules::ReplacementInstance>,
}
