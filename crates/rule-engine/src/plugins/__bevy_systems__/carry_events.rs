use bevy::prelude::{In, MessageReader, MessageWriter};
use magic_vocabulary::logic::event::Event;

use crate::Did;
use crate::Resolve;
use crate::plugins::{Actor, traits::into_outcome::IntoOutcome};

pub fn carry_events<E: Event + Clone, Out: IntoOutcome>(
    In(out): In<Out>,
    mut resolves: MessageReader<Resolve<E>>,
    mut did: MessageWriter<Did<E>>,
    mut actor: Actor,
) {
    let originals: Vec<E> = resolves.read().map(|resolve| (**resolve).clone()).collect();
    let (outcome, questions) = out.into_outcome();
    for question in &questions {
        actor.ask(question);
    }
    actor.execute(&outcome, E::ID);
    for original in originals {
        did.write(Did(original));
    }
}
