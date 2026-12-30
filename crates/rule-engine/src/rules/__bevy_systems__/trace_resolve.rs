use bevy::prelude::MessageReader;
use magic_vocabulary::logic::event::Event;

use crate::Resolve;

pub fn trace_resolve<E: Event>(mut resolved: MessageReader<Resolve<E>>) {
    for _event in resolved.read() {
        bevy::log::trace!(
            target: "verdigris::event",
            step = "resolve",
            event = ?E::ID,
            "event step"
        );
    }
}
