use bevy::prelude::{MessageReader, ResMut};
use magic_vocabulary::logic::event::Event;

use crate::Attempt;
use crate::EventsAnnounced;
use crate::rules;

pub fn count_announced_events<E: Event>(
    mut attempts: MessageReader<Attempt<E>>,
    mut replaced: MessageReader<rules::ReplacedAttempt<E>>,
    mut announced: ResMut<EventsAnnounced>,
) {
    let count = attempts.read().count().saturating_add(replaced.read().count());
    let count = u64::try_from(count).unwrap_or_default();
    **announced = (**announced).saturating_add(count);
}
