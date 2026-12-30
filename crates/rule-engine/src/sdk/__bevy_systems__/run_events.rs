use bevy::prelude::{MessageReader, MessageWriter};
use vocabulary::logic::event::Event;

use crate::Did;
use crate::Resolve;
use crate::sdk;
use crate::sdk::{Actor, EventEntry, EventRule, Events, Phase, ViewSource};

pub fn run_events<E: sdk::traits::plain_event::PlainEvent>(
    rule: EventRule,
    mut resolves: MessageReader<Resolve<E::Engine>>,
    source: &ViewSource,
    mut actor: Actor,
    mut did: MessageWriter<Did<E::Engine>>,
) {
    let originals: Vec<E::Engine> = resolves.read().map(|resolve| (**resolve).clone()).collect();
    if originals.is_empty() {
        return;
    }
    let events = Events {
        entries: originals
            .iter()
            .map(|engine| EventEntry {
                phase: Phase::Resolving,
                data: E::data(engine),
            })
            .collect(),
    };
    let view = source.snapshot(Vec::new());
    let outcome = rule(&view, &events);
    actor.execute(&outcome, E::Engine::ID);
    for original in originals {
        did.write(Did(original));
    }
}
