use bevy::prelude::MessageReader;
use magic_vocabulary::logic::Outcome;
use magic_vocabulary::logic::event::Event;

use crate::Resolve;

pub fn event_rule<E, F>(
    mut rule: F,
) -> impl FnMut(MessageReader<Resolve<E>>) -> Outcome + Send + 'static
where
    E: Event + Clone + Send + Sync + 'static,
    F: FnMut(E) -> Outcome + Send + 'static,
{
    move |mut resolves: MessageReader<Resolve<E>>| {
        resolves.read().map(|resolve| rule((**resolve).clone())).collect()
    }
}
