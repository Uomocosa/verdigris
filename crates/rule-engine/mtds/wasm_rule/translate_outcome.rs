use magic_vocabulary::logic::event::Event as _;
use magic_vocabulary::logic::{Action, ArgValue, Outcome, PutObjects};
use magic_vocabulary::terms;

use crate::plugins;

pub fn translate_outcome(wasm: &plugins::WasmRule, outcome: &Outcome) -> Result<Outcome, String> {
    let mut actions = Vec::new();
    for action in &outcome.actions {
        actions.push(match action {
            Action::Put { objects, zone } => Action::Put {
                objects: match objects {
                    PutObjects::Cards(cards) => {
                        let mut translated = Vec::new();
                        for card in cards {
                            translated.push(wasm.translate_entity(*card)?);
                        }
                        PutObjects::Cards(translated)
                    }
                    PutObjects::TopOf { zone, count } => PutObjects::TopOf {
                        zone: wasm.translate_zone(*zone)?,
                        count: *count,
                    },
                },
                zone: wasm.translate_zone(*zone)?,
            },
            Action::Event { event } => {
                if !matches!(
                    event.id,
                    magic_vocabulary::events::LoseGame::ID
                        | magic_vocabulary::events::LoseLife::ID
                        | magic_vocabulary::events::GainLife::ID
                        | magic_vocabulary::events::WinGame::ID
                        | magic_vocabulary::events::RemoveCounters::ID
                ) {
                    return Err(format!(
                        "{} wasm rule: the guest named unknown event {:?}: refused",
                        wasm.id, event.id
                    ));
                }
                let mut args = Vec::new();
                for (id, value) in &event.args {
                    let value = match value {
                        ArgValue::Player(player) => {
                            ArgValue::Player(wasm.translate_player(*player)?)
                        }
                        ArgValue::Entity(entity) => {
                            ArgValue::Entity(wasm.translate_entity(*entity)?)
                        }
                        ArgValue::Entities(entities) => {
                            let mut translated = Vec::new();
                            for entity in entities {
                                translated.push(wasm.translate_entity(*entity)?);
                            }
                            ArgValue::Entities(translated)
                        }
                        other => other.clone(),
                    };
                    args.push((*id, value));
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
                subject: *wasm.translate_player(terms::PlayerId(*subject))?,
                number: *number,
                delta: *delta,
            },
            Action::Becomes {
                subject,
                state,
                held,
            } => Action::Becomes {
                subject: *wasm.translate_player(terms::PlayerId(*subject))?,
                state: *state,
                held: *held,
            },
        });
    }
    Ok(Outcome { actions })
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use magic_vocabulary::logic::Outcome;
    use magic_vocabulary::prelude::{EXILE, LIBRARY, put, top};

    use crate::players;
    use crate::plugins::WasmRule;

    use super::translate_outcome;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_bits(9));
        let mut wasm = WasmRule::from_wasm(&[], 10);
        let handle = wasm.handle_for(player);
        let guest_player = magic_vocabulary::terms::PlayerId(Entity::from_bits(u64::from(handle)));
        let outcome = put(top(5).of(LIBRARY.of(guest_player))).into(EXILE.of(guest_player));
        assert_eq!(
            translate_outcome(&wasm, &outcome).unwrap(),
            put(top(5).of(LIBRARY.of(player))).into(EXILE.of(player))
        );
        assert!(translate_outcome(&wasm, &Outcome::nothing()).unwrap().is_empty());
    }
}
