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
        bevy::log::trace!(target: "verdigris::plugin", player = ?question.player, "performed-event wasm rule asked a question; the guest is not called again with the answer (known bug: a_wasm_mill_rule_that_asks_is_called_again_with_the_answer)");
        actor.ask(question);
    }
    actor.execute(&outcome, E::ID);
    for original in originals {
        did.write(Did(original));
    }
}
