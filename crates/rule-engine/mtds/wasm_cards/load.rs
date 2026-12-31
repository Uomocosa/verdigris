use magic_vocabulary::logic::Cards;

use crate::plugins;

pub fn load(wasm: &mut plugins::WasmCards) -> Result<Cards, String> {
    let Some(module) = &wasm.module else {
        return Err(wasm
            .errors
            .first()
            .cloned()
            .unwrap_or_else(|| String::from("wasm cards: no module loaded")));
    };
    let input = postcard::to_allocvec(&wasm.switch)
        .map_err(|error| format!("encoding the guest input: {error}"))?;
    let bytes =
        plugins::WasmGuest::call(module, wasm.fuel, &input, plugins::MAX_PLUGIN_CARD_BYTES)?;
    wasm.decode_cards(&bytes)
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::logic::CardRequest;

    use crate::plugins::WasmCards;

    use super::load;

    const GUEST: &[u8] =
        include_bytes!("../../../../plugins/examples/custom-cards/custom_cards.wasm");

    #[test]
    fn test_usage() {
        let mut wasm = WasmCards::from_wasm(GUEST, 1_000_000, 0);
        let handed = load(&mut wasm).unwrap();
        assert_eq!(handed.requests.len(), 3);
        let names: Vec<String> = handed
            .requests
            .iter()
            .map(|request| match request {
                CardRequest::Add(definition) | CardRequest::Replace(definition) => {
                    definition.name.to_string()
                }
                CardRequest::Remove(name) => name.to_string(),
            })
            .collect();
        assert_eq!(names, ["Moss Librarian", "Quiet Lantern", "Lightning Bolt"]);
        let mut looping = WasmCards::from_wasm(GUEST, 10_000, 1);
        assert!(
            load(&mut looping).is_err(),
            "out of fuel is refused, not a panic"
        );
        let mut broken = WasmCards::from_wasm(&[], 10, 0);
        assert!(load(&mut broken).is_err(), "no module is refused");
    }
}
