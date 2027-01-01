use bevy::prelude::{Entity, In};
use magic_vocabulary::logic::event::Event;

use crate::Did;
use crate::plugins::{
    Actor, DidWriter, PendingQuestion, ResolveReader, TappedQuery,
    traits::into_outcome::IntoOutcome,
};

pub fn carry_taps_untaps<E, Out, P>(
    permanent: P,
    did_when_tapped: bool,
) -> impl FnMut(In<Out>, ResolveReader<'_, '_, E>, DidWriter<'_, E>, TappedQuery<'_, '_>, Actor)
+ Send
+ 'static
where
    E: Event + Clone,
    Out: IntoOutcome,
    P: Fn(&E) -> Entity + Send + Sync + 'static,
{
    let mut held: Vec<(E, bool)> = Vec::new();
    let mut asked: Vec<PendingQuestion> = Vec::new();
    move |In(out): In<Out>,
          mut resolves: ResolveReader<'_, '_, E>,
          mut did_events: DidWriter<'_, E>,
          tapped: TappedQuery<'_, '_>,
          mut actor: Actor| {
        let fresh_events: Vec<E> = resolves.read().map(|event| (**event).clone()).collect();
        let fresh: Vec<(E, bool)> = fresh_events
            .into_iter()
            .map(|event| {
                let was_tapped = tapped.get(permanent(&event)).is_ok();
                bevy::log::trace!(
                    target: "verdigris::tap-untap",
                    event = ?E::ID,
                    permanent = ?permanent(&event),
                    was_tapped,
                    "tap/untap resolved"
                );
                (event, was_tapped == did_when_tapped)
            })
            .collect();
        held.extend(fresh);
        let (outcome, questions) = out.into_outcome();
        if !questions.is_empty() {
            for question in &questions {
                if !asked.contains(question) {
                    bevy::log::trace!(target: "verdigris::plugin", player = ?question.player, "performed-event tap/untap rule asked a question; its outcome and Did wait for the answer (608.2c, 608.2d)");
                    actor.ask(question);
                    asked.push(question.clone());
                }
            }
            return;
        }
        asked.clear();
        actor.execute(&outcome, E::ID);
        for (event, happened) in std::mem::take(&mut held) {
            if happened {
                did_events.write(Did(event));
            }
        }
    }
}
