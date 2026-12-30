use bevy::prelude::{MessageReader, MessageWriter};
use vocabulary::logic::arg_value::ArgValue as EngineArgValue;
use vocabulary::logic::event::Event;
use vocabulary::logic::event_args::EventArgs;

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
            .map(|engine| {
                let mut args = Vec::new();
                for arg_id in E::Engine::args() {
                    if let Some(value) = engine.arg(*arg_id) {
                        args.push(sdk::NamedArg {
                            name: (**arg_id).to_owned(),
                            value: match value {
                                EngineArgValue::Entity(entity) => {
                                    sdk::ArgValue::Card(sdk::CardId(entity.to_bits()))
                                }
                                EngineArgValue::Entities(entities) => sdk::ArgValue::Cards(
                                    entities
                                        .into_iter()
                                        .map(|entity| sdk::CardId(entity.to_bits()))
                                        .collect(),
                                ),
                                EngineArgValue::Player(player) => {
                                    sdk::ArgValue::Player(sdk::PlayerId(player.to_bits()))
                                }
                                EngineArgValue::ObjectOrPlayer(found) => {
                                    sdk::ArgValue::ObjectOrPlayer(Box::new(match found {
                                        vocabulary::terms::ObjectOrPlayer::Object(entity) => {
                                            sdk::ObjectOrPlayer::Card(sdk::CardId(entity.to_bits()))
                                        }
                                        vocabulary::terms::ObjectOrPlayer::Player(player) => {
                                            sdk::ObjectOrPlayer::Player(sdk::PlayerId(
                                                player.to_bits(),
                                            ))
                                        }
                                    }))
                                }
                                EngineArgValue::Amount(amount) => sdk::ArgValue::Amount(amount),
                                EngineArgValue::Event(id) => sdk::ArgValue::Event((*id).to_owned()),
                                EngineArgValue::Counter(id) => {
                                    sdk::ArgValue::Counter((*id).to_owned())
                                }
                            },
                        });
                    }
                }
                EventEntry {
                    phase: Phase::Resolve,
                    data: sdk::EventData {
                        id: (*E::Engine::ID).to_owned(),
                        args,
                    },
                }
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
