use bevy::prelude::Entity;
use magic_vocabulary::logic::{ArgValue, EventById};
use magic_vocabulary::terms::PlayerId;
use verdigris_plugin::Call;

use crate::players;
use crate::plugins;

const MAX_OUTPUT: u32 = 1_000_000;

pub fn run_events_game(
    wasm: &mut plugins::WasmRule,
    events: &[EventById],
    game: magic_engine::Game,
    snapshot: Option<&plugins::GameSnapshot<'_, '_>>,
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
    let input = postcard::to_allocvec(&Call {
        events: handed,
        game,
    })
    .map_err(|error| format!("encoding the guest input: {error}"))?;
    let Some(module) = wasm.module.clone() else {
        return Err(wasm
            .errors
            .first()
            .cloned()
            .unwrap_or_else(|| format!("{} wasm rule: no module loaded", wasm.id)));
    };
    let fuel = wasm.fuel;
    let rule_name = wasm.rule.clone();
    let reads = snapshot.map(|snapshot| plugins::WasmReads {
        snapshot: *snapshot,
        guest: &mut *wasm,
        count: 0,
    });
    let bytes = plugins::WasmGuest::call(&module, fuel, &rule_name, &input, MAX_OUTPUT, reads)?;
    let (outcome, questions) = wasm.decode(&bytes)?;
    wasm.last_questions.clone_from(&questions);
    Ok((outcome, questions))
}

#[cfg(test)]
mod tests {
    use crate::testing;
    use bevy::prelude::Entity;
    use magic_vocabulary::logic::EventById;

    use crate::players;
    use crate::plugins::WasmRule;

    use super::run_events_game;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_bits(3));
        let loss = EventById::lose_life(magic_vocabulary::terms::PlayerId(*player), 4);
        let mut wasm = WasmRule::from_wasm_for_rule(
            "119.3",
            &testing::wasm_guest_bytes("wasm_mill_guest").unwrap(),
            1_000_000,
        );
        let (outcome, questions) =
            run_events_game(&mut wasm, &[loss], magic_engine::Game::default(), None).unwrap();
        assert_eq!(outcome.actions.len(), 1);
        assert_eq!(questions.len(), 0);
    }
}
