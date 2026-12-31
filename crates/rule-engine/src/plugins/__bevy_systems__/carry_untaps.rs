use bevy::prelude::{In, MessageReader, MessageWriter, Query, With};
use magic_vocabulary::logic::event::Event;

use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;
use crate::plugins::{Actor, traits::into_outcome::IntoOutcome};

pub fn carry_untaps<Out: IntoOutcome>(
    In(out): In<Out>,
    mut untaps: MessageReader<Resolve<events::Untap>>,
    mut did_untaps: MessageWriter<Did<events::Untap>>,
    tapped: Query<(), With<cards::Tapped>>,
    mut actor: Actor,
) {
    let untapped: Vec<(events::Untap, bool)> = untaps
        .read()
        .map(|untap| {
            let was_tapped = tapped.get(untap.permanent).is_ok();
            bevy::log::trace!(
                target: "verdigris::701.26b",
                permanent = ?untap.permanent,
                cause = ?untap.cause,
                was_tapped,
                "untap resolved"
            );
            (**untap, was_tapped)
        })
        .collect();
    let (outcome, questions) = out.into_outcome();
    for question in &questions {
        actor.ask(question);
    }
    actor.execute(&outcome, events::Untap::ID);
    for (untap, was_tapped) in untapped {
        if was_tapped {
            did_untaps.write(Did(untap));
        }
    }
}
