use bevy::prelude::In;
use magic_vocabulary::logic::event::Event;

use crate::Did;
use crate::events;
use crate::plugins::{
    Actor, DidWriter, PendingQuestion, ResolveReader, TappedQuery,
    traits::into_outcome::IntoOutcome,
};

pub fn carry_untaps<Out: IntoOutcome>() -> impl FnMut(
    In<Out>,
    ResolveReader<'_, '_, events::Untap>,
    DidWriter<'_, events::Untap>,
    TappedQuery<'_, '_>,
    Actor,
) + Send
+ 'static {
    let mut held: Vec<(events::Untap, bool)> = Vec::new();
    let mut asked: Vec<PendingQuestion> = Vec::new();
    move |In(out): In<Out>,
          mut untaps: ResolveReader<'_, '_, events::Untap>,
          mut did_untaps: DidWriter<'_, events::Untap>,
          tapped: TappedQuery<'_, '_>,
          mut actor: Actor| {
        let fresh_events: Vec<events::Untap> = untaps.read().map(|untap| **untap).collect();
        let fresh: Vec<(events::Untap, bool)> = fresh_events
            .into_iter()
            .map(|untap| {
                let was_tapped = tapped.get(untap.permanent).is_ok();
                bevy::log::trace!(
                    target: "verdigris::701.26b",
                    permanent = ?untap.permanent,
                    cause = ?untap.cause,
                    was_tapped,
                    "untap resolved"
                );
                (untap, was_tapped)
            })
            .collect();
        held.extend(fresh);
        let (outcome, questions) = out.into_outcome();
        if !questions.is_empty() {
            for question in &questions {
                if !asked.contains(question) {
                    bevy::log::trace!(target: "verdigris::plugin", player = ?question.player, "performed-event untap rule asked a question; its outcome and Did wait for the answer (608.2c, 608.2d)");
                    actor.ask(question);
                    asked.push(question.clone());
                }
            }
            return;
        }
        asked.clear();
        actor.execute(&outcome, events::Untap::ID);
        for (untap, was_tapped) in std::mem::take(&mut held) {
            if was_tapped {
                did_untaps.write(Did(untap));
            }
        }
    }
}
