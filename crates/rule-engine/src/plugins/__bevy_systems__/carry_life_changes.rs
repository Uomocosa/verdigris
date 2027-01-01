use bevy::prelude::In;
use magic_vocabulary::logic::event::Event;

use crate::Did;
use crate::events;
use crate::plugins::{
    Actor, DidWriter, LifeGains, LifeLosses, PendingQuestion, traits::into_outcome::IntoOutcome,
};

pub fn carry_life_changes<Out: IntoOutcome>() -> impl FnMut(
    In<Out>,
    LifeLosses<'_, '_>,
    LifeGains<'_, '_>,
    DidWriter<'_, events::LoseLife>,
    DidWriter<'_, events::GainLife>,
    Actor,
) + Send
+ 'static {
    let mut held_losses: Vec<events::LoseLife> = Vec::new();
    let mut held_gains: Vec<events::GainLife> = Vec::new();
    let mut asked: Vec<PendingQuestion> = Vec::new();
    move |In(out): In<Out>,
          mut losses: LifeLosses<'_, '_>,
          mut gains: LifeGains<'_, '_>,
          mut did_losses: DidWriter<'_, events::LoseLife>,
          mut did_gains: DidWriter<'_, events::GainLife>,
          mut actor: Actor| {
        held_losses.extend(losses.read().map(|loss| (**loss).clone()));
        held_gains.extend(gains.read().map(|gain| **gain));
        let (outcome, questions) = out.into_outcome();
        if !questions.is_empty() {
            for question in &questions {
                if !asked.contains(question) {
                    bevy::log::trace!(target: "verdigris::plugin", player = ?question.player, "performed-event life rule asked a question; its outcome and Did wait for the answer (608.2c, 608.2d)");
                    actor.ask(question);
                    asked.push(question.clone());
                }
            }
            return;
        }
        asked.clear();
        actor.execute(&outcome, events::LoseLife::ID);
        let mut performed = false;
        for loss in std::mem::take(&mut held_losses) {
            if loss.amount > 0 {
                performed = true;
                did_losses.write(Did(loss));
            }
        }
        for gain in std::mem::take(&mut held_gains) {
            if gain.amount > 0 {
                performed = true;
                did_gains.write(Did(gain));
            }
        }
        if performed {
            **actor.performed = true;
        }
    }
}
