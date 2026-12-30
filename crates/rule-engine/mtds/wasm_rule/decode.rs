use magic_vocabulary::datalog::Symbols;
use magic_vocabulary::logic::event::Event as _;
use magic_vocabulary::logic::{Action, ArgValue, Outcome, PutObjects};
use magic_vocabulary::terms;
use serde::Deserialize;

use crate::sdk;

pub fn decode(wasm: &mut sdk::WasmRule, bytes: &[u8]) -> Result<sdk::CarriedOutcome, String> {
    let (read, left) = Symbols::with_name_budget(wasm.name_budget_left, || {
        let mut deserializer = postcard::Deserializer::from_bytes(bytes);
        let reply = verdigris_plugin::Reply::deserialize(sdk::DepthLimitedDeserializer::new(
            &mut deserializer,
        ))
        .map_err(|error| format!("the guest output is not a reply: {error}"))?;
        let questions = reply.questions;
        let outcome = reply.outcome;
        let rest = deserializer
            .finalize()
            .map_err(|error| format!("the guest output is not an outcome: {error}"))?;
        if !rest.is_empty() {
            return Err(String::from("the guest output has trailing bytes"));
        }
        Ok((outcome, questions))
    });
    wasm.name_budget_left = left;
    let (outcome, guest_questions) = read?;
    wasm.validate(&outcome)?;
    let mut actions = Vec::new();
    for action in outcome.actions {
        actions.push(match action {
            Action::Put { objects, zone } => Action::Put {
                objects: match objects {
                    PutObjects::Cards(cards) => {
                        let mut translated = Vec::new();
                        for card in cards {
                            translated.push(wasm.translate_entity(card)?);
                        }
                        PutObjects::Cards(translated)
                    }
                    PutObjects::TopOf { zone, count } => PutObjects::TopOf {
                        zone: wasm.translate_zone(zone)?,
                        count,
                    },
                },
                zone: wasm.translate_zone(zone)?,
            },
            Action::Event { event } => {
                if !matches!(
                    event.id,
                    magic_vocabulary::events::LoseGame::ID
                        | magic_vocabulary::events::LoseLife::ID
                        | magic_vocabulary::events::GainLife::ID
                        | magic_vocabulary::events::WinGame::ID
                ) {
                    return Err(format!(
                        "{} wasm rule: the guest named unknown event {:?}: refused",
                        wasm.id, event.id
                    ));
                }
                let mut args = Vec::new();
                for (id, value) in event.args {
                    let value = match value {
                        ArgValue::Player(player) => {
                            ArgValue::Player(wasm.translate_player(player)?)
                        }
                        ArgValue::Entity(entity) => {
                            ArgValue::Entity(wasm.translate_entity(entity)?)
                        }
                        ArgValue::Entities(entities) => {
                            let mut translated = Vec::new();
                            for entity in entities {
                                translated.push(wasm.translate_entity(entity)?);
                            }
                            ArgValue::Entities(translated)
                        }
                        other => other,
                    };
                    args.push((id, value));
                }
                Action::Event {
                    event: magic_vocabulary::logic::EventById { id: event.id, args },
                }
            }
            Action::ChangeNumber {
                subject,
                number,
                delta,
            } => Action::ChangeNumber {
                subject: *wasm.translate_player(terms::PlayerId(subject))?,
                number,
                delta,
            },
            Action::Becomes {
                subject,
                state,
                held,
            } => Action::Becomes {
                subject: *wasm.translate_player(terms::PlayerId(subject))?,
                state,
                held,
            },
        });
    }
    let questions = wasm.translate_questions(guest_questions)?;
    Ok((Outcome { actions }, questions))
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use magic_vocabulary::logic::Outcome;
    use magic_vocabulary::prelude::{EXILE, LIBRARY, put, top};
    use magic_vocabulary::terms;

    use crate::players;
    use crate::sdk::WasmRule;

    use super::decode;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_bits(9));
        let mut wasm = WasmRule::from_wasm(&[], 10, 0);
        let handle = wasm.handle_for(player);
        let guest_player = magic_vocabulary::terms::PlayerId(Entity::from_bits(u64::from(handle)));
        let outcome = put(top(5).of(LIBRARY.of(guest_player))).into(EXILE.of(guest_player));
        let bytes = postcard::to_allocvec(&verdigris_plugin::Reply {
            outcome,
            questions: Vec::new(),
        })
        .unwrap();
        let (decoded, _questions) = decode(&mut wasm, &bytes).unwrap();
        assert_eq!(decoded.actions.len(), 1);
        assert_eq!(
            decoded,
            put(top(5).of(LIBRARY.of(player))).into(EXILE.of(player))
        );
        let unknowns = [
            Outcome {
                actions: vec![magic_vocabulary::logic::Action::Event {
                    event: magic_vocabulary::logic::EventById {
                        id: terms::EventId("999.9/bogus"),
                        args: Vec::new(),
                    },
                }],
            },
            Outcome {
                actions: vec![magic_vocabulary::logic::Action::ChangeNumber {
                    subject: Entity::from_bits(u64::from(handle)),
                    number: terms::ComponentId("999/bogus"),
                    delta: 1,
                }],
            },
            Outcome {
                actions: vec![magic_vocabulary::logic::Action::Becomes {
                    subject: Entity::from_bits(u64::from(handle)),
                    state: terms::ComponentId("999/bogus"),
                    held: true,
                }],
            },
        ];
        for unknown in unknowns {
            let bytes = postcard::to_allocvec(&verdigris_plugin::Reply {
                outcome: unknown,
                questions: Vec::new(),
            })
            .unwrap();
            assert!(
                decode(&mut wasm, &bytes).is_err(),
                "unknown guest ids are refused"
            );
        }
        assert!(
            decode(&mut wasm, &[0x80]).is_err(),
            "truncated bytes are refused"
        );
        let mut trailing = bytes;
        trailing.push(0);
        assert!(
            decode(&mut wasm, &trailing).is_err(),
            "trailing bytes are refused"
        );
        let named_zone = magic_vocabulary::terms::Zone::Owned {
            name: magic_vocabulary::terms::OwnedZoneName::new(
                magic_vocabulary::terms::ZoneName::Library,
            ),
            of: magic_vocabulary::terms::Subject::One(magic_vocabulary::terms::ArgRef::Arg(
                magic_vocabulary::terms::ArgId("cardbytes-budget-test/guest-name"),
            )),
        };
        let named = put(top(1).of(named_zone)).into(EXILE.of(guest_player));
        let named_bytes = postcard::to_allocvec(&verdigris_plugin::Reply {
            outcome: named,
            questions: Vec::new(),
        })
        .unwrap();
        wasm.name_budget_left = 0;
        assert!(
            decode(&mut wasm, &named_bytes).is_err(),
            "a new name over the guest's budget is refused"
        );
        assert_eq!(wasm.name_budget_left, 0);
        wasm.name_budget_left = 1;
        assert!(decode(&mut wasm, &named_bytes).is_ok());
        assert_eq!(wasm.name_budget_left, 0, "the new name spent the budget");
        assert!(
            decode(&mut wasm, &named_bytes).is_ok(),
            "the same name again is already known, so it is free"
        );
    }
}
