use bevy::prelude::MessageReader;
use magic_vocabulary::logic::event::Event;

use crate::Attempt;
use crate::rules;

pub fn trace_attempt<E: Event>(
    mut attempts: MessageReader<Attempt<E>>,
    mut replaced: MessageReader<rules::ReplacedAttempt<E>>,
) {
    for _attempt in attempts.read() {
        bevy::log::trace!(
            target: "verdigris::event",
            step = "attempt",
            event = ?E::ID,
            "event step"
        );
    }
    for _attempt in replaced.read() {
        bevy::log::trace!(
            target: "verdigris::event",
            step = "replaced",
            event = ?E::ID,
            "event step"
        );
    }
}
