use vocabulary::logic::CardDefinition;

use crate::sdk;

pub fn load(wasm: &mut sdk::WasmCards) -> Result<Vec<CardDefinition>, String> {
    let Some(module) = &wasm.module else {
        return Err(wasm
            .errors
            .first()
            .cloned()
            .unwrap_or_else(|| String::from("wasm cards: no module loaded")));
    };
    let input = postcard::to_allocvec(&wasm.switch)
        .map_err(|error| format!("encoding the guest input: {error}"))?;
    let bytes = sdk::WasmGuest::call(module, wasm.fuel, &input, sdk::MAX_PLUGIN_CARD_BYTES)?;
    wasm.decode_cards(&bytes)
}

#[cfg(test)]
mod tests {
    use crate::sdk::WasmCards;

    use super::load;

    const GUEST: &[u8] = include_bytes!("../../tests/fixtures/wasm_cards_guest/custom_cards.wasm");

    #[test]
    fn test_usage() {
        let mut wasm = WasmCards::from_wasm(GUEST, 1_000_000, 0);
        let cards = load(&mut wasm).unwrap();
        assert_eq!(cards.len(), 2);
        let names: Vec<String> = cards.iter().map(|card| card.name.to_string()).collect();
        assert_eq!(names, ["Moss Librarian", "Quiet Lantern"]);
        let mut looping = WasmCards::from_wasm(GUEST, 10_000, 1);
        assert!(
            load(&mut looping).is_err(),
            "out of fuel is refused, not a panic"
        );
        let mut broken = WasmCards::from_wasm(&[], 10, 0);
        assert!(load(&mut broken).is_err(), "no module is refused");
    }
}
