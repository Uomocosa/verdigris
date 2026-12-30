use bevy::prelude::Entity;
use magic_vocabulary::events::Mill;
use magic_vocabulary::logic::Outcome;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms::PlayerId;

use crate::players;
use crate::sdk;

const MAX_OUTPUT: u32 = 1_000_000;

pub fn run(
    wasm: &mut sdk::WasmMill,
    mills: &[(players::PlayerId, u32)],
) -> Result<Outcome, String> {
    let handed: Vec<Mill> = mills
        .iter()
        .map(|(player, amount)| Mill {
            player: PlayerId(Entity::from_bits(u64::from(wasm.handle_for(*player)))),
            amount: *amount,
            cause: Mill::ID,
        })
        .collect();
    let input = postcard::to_allocvec(&(
        wasm.switch,
        handed,
        Vec::<magic_vocabulary::logic::EventById>::new(),
    ))
    .map_err(|error| format!("encoding the guest input: {error}"))?;
    let Some(module) = &wasm.module else {
        return Err(wasm
            .errors
            .first()
            .cloned()
            .unwrap_or_else(|| String::from("701.17a wasm rule: no module loaded")));
    };
    let bytes = sdk::WasmGuest::call(module, wasm.fuel, &input, MAX_OUTPUT)?;
    wasm.decode(&bytes)
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::sdk::WasmMill;

    use super::run;

    const GUEST: &[u8] =
        include_bytes!("../../tests/fixtures/wasm_mill_guest/mill_into_exile.wasm");

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_bits(3));
        let mut wasm = WasmMill::from_wasm(GUEST, 1_000_000, 0);
        let outcome = run(&mut wasm, &[(player, 2)]).unwrap();
        assert_eq!(outcome.actions.len(), 1);
        let mut looping = WasmMill::from_wasm(GUEST, 10_000, 1);
        assert!(run(&mut looping, &[(player, 2)]).is_err());
    }
}
