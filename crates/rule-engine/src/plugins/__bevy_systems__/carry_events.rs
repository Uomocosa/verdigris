use bevy::prelude::In;
use magic_vocabulary::logic::event::Event;

use crate::Did;
use crate::plugins::{
    Actor, DidWriter, PendingQuestion, ResolveReader, traits::into_outcome::IntoOutcome,
};

pub fn carry_events<E: Event + Clone, Out: IntoOutcome>()
-> impl FnMut(In<Out>, ResolveReader<'_, '_, E>, DidWriter<'_, E>, Actor) + Send + 'static {
    let mut held: Vec<E> = Vec::new();
    let mut asked: Vec<PendingQuestion> = Vec::new();
    move |In(out): In<Out>,
          mut resolves: ResolveReader<'_, '_, E>,
          mut did: DidWriter<'_, E>,
          mut actor: Actor| {
        held.extend(resolves.read().map(|resolve| (**resolve).clone()));
        let (outcome, questions) = out.into_outcome();
        if !questions.is_empty() {
            for question in &questions {
                if !asked.contains(question) {
                    bevy::log::trace!(target: "verdigris::plugin", player = ?question.player, "performed-event rule asked a question; its outcome and Did wait for the answer (608.2c, 608.2d)");
                    actor.ask(question);
                    asked.push(question.clone());
                }
            }
            return;
        }
        asked.clear();
        actor.execute(&outcome, E::ID);
        for original in std::mem::take(&mut held) {
            did.write(Did(original));
        }
    }
}
