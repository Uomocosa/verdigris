use bevy::prelude::{In, MessageReader, MessageWriter};
use magic_vocabulary::logic::event::Event;

use crate::Did;
use crate::Resolve;
use crate::events;
use crate::plugins::{Actor, traits::into_outcome::IntoOutcome};

pub fn carry_life_changes<Out: IntoOutcome>(
    In(out): In<Out>,
    mut losses: MessageReader<Resolve<events::LoseLife>>,
    mut gains: MessageReader<Resolve<events::GainLife>>,
    mut did_losses: MessageWriter<Did<events::LoseLife>>,
    mut did_gains: MessageWriter<Did<events::GainLife>>,
    mut actor: Actor,
) {
    let lost: Vec<events::LoseLife> = losses.read().map(|loss| (**loss).clone()).collect();
    let gained: Vec<events::GainLife> = gains.read().map(|gain| **gain).collect();
    let (outcome, questions) = out.into_outcome();
    for question in &questions {
        bevy::log::trace!(target: "verdigris::plugin", player = ?question.player, "performed-event wasm life rule asked a question; the guest is not called again with the answer (known bug: a_wasm_mill_rule_that_asks_is_called_again_with_the_answer)");
        actor.ask(question);
    }
    actor.execute(&outcome, events::LoseLife::ID);
    for loss in lost {
        if loss.amount > 0 {
            did_losses.write(Did(loss));
        }
    }
    for gain in gained {
        if gain.amount > 0 {
            did_gains.write(Did(gain));
        }
    }
}
