use bevy::ecs::system::ResMut;
use bevy::prelude::MessageReader;
use magic_vocabulary::logic::Outcome;

use crate::Resolve;
use crate::events;
use crate::players;
use crate::sdk;

pub fn mill_system(
    mut mills: MessageReader<Resolve<events::Mill>>,
    mut wasm: ResMut<sdk::WasmMill>,
) -> Outcome {
    let collected: Vec<(players::PlayerId, u32)> =
        mills.read().map(|mill| (mill.player, mill.amount)).collect();
    if collected.is_empty() {
        return Outcome::nothing();
    }
    match wasm.run(&collected) {
        Ok(outcome) => outcome,
        Err(error) => {
            let named = format!("701.17a wasm rule: {error}");
            bevy::log::error!(target: "verdigris::701.17a", "{named}");
            wasm.errors.push(named);
            Outcome::nothing()
        }
    }
}
