use crate::terms;
use bevy::prelude::Message;

use crate::logic::event::Event;

/// 614.1.
///
/// Some continuous effects are replacement effects. Like prevention effects (see rule 615),
/// replacement effects apply continuously as events happen—they aren’t locked in ahead of time.
/// Such effects watch for a particular event that would happen and completely or partially replace
/// that event with a different event. They act like “shields” around whatever they’re affecting.
#[derive(Message, Clone, Debug)]
pub struct ReplacedAttempt<E: Event> {
    pub event: E,
    pub applied: Vec<terms::ReplacementInstance>,
}
