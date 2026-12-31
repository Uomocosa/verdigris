use bevy::prelude::Entity;
use magic_vocabulary::logic::{ArgValue, EventById};
use magic_vocabulary::terms::PlayerId;
use verdigris_plugin::Call;

use crate::players;
use crate::plugins;

const MAX_OUTPUT: u32 = 1_000_000;

pub fn run_events(
    wasm: &mut plugins::WasmRule,
    events: &[EventById],
) -> Result<plugins::CarriedOutcome, String> {
    let handed: Vec<EventById> = events
        .iter()
        .map(|event| EventById {
            id: event.id,
            args: event
                .args
                .iter()
                .map(|(id, value)| {
                    let value = match value {
                        ArgValue::Player(player) => {
                            let handle = wasm.handle_for(players::PlayerId(**player));
                            ArgValue::Player(PlayerId(Entity::from_bits(u64::from(handle))))
                        }
                        ArgValue::Entity(entity) => {
                            let handle = wasm.handle_for_entity(*entity);
                            ArgValue::Entity(Entity::from_bits(u64::from(handle)))
                        }
                        ArgValue::Entities(entities) => ArgValue::Entities(
                            entities
                                .iter()
                                .map(|entity| {
                                    let handle = wasm.handle_for_entity(*entity);
                                    Entity::from_bits(u64::from(handle))
                                })
                                .collect(),
                        ),
                        other => other.clone(),
                    };
                    (*id, value)
                })
                .collect(),
        })
        .collect();
    let input = postcard::to_allocvec(&(
        wasm.switch,
        Call {
            events: handed,
            game: magic_engine::Game::default(),
        },
    ))
    .map_err(|error| format!("encoding the guest input: {error}"))?;
    let Some(module) = &wasm.module else {
        return Err(wasm
            .errors
            .first()
            .cloned()
            .unwrap_or_else(|| format!("{} wasm rule: no module loaded", wasm.id)));
    };
    let bytes = plugins::WasmGuest::call(module, wasm.fuel, &input, MAX_OUTPUT)?;
    wasm.decode(&bytes)
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use magic_vocabulary::events;
    use magic_vocabulary::logic::EventById;
    use magic_vocabulary::logic::event::Event as _;

    use crate::players;
    use crate::plugins::WasmRule;

    use super::run_events;

    const GUEST: &[u8] =
        include_bytes!("../../tests/fixtures/wasm_mill_guest/mill_into_exile.wasm");

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_bits(3));
        let loss = EventById::lose_life(magic_vocabulary::terms::PlayerId(*player), 4);
        let mut wasm = WasmRule::from_wasm_for_rule("119.3", GUEST, 1_000_000, 0);
        let (outcome, _questions) = run_events(&mut wasm, &[loss]).unwrap();
        assert_eq!(
            outcome.actions,
            vec![magic_vocabulary::logic::Action::ChangeNumber {
                subject: *player,
                number: <magic_vocabulary::terms::Life as magic_vocabulary::logic::ComponentIdentity>::ID,
                delta: -4,
            }]
        );
        assert_eq!(events::LoseLife::ID.0, "119.3/lose-life");
    }
}
