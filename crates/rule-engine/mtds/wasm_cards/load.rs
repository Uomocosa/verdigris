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
    let bytes = plugins::WasmGuest::call(
        module,
        wasm.fuel,
        &wasm.rule,
        &[],
        plugins::MAX_PLUGIN_CARD_BYTES,
        None,
    )?;
    wasm.decode_cards(&bytes)
}

#[cfg(test)]
mod tests {
    use crate::testing;
    use magic_vocabulary::logic::CardRequest;

    use crate::plugins::WasmCards;

    use super::load;

    #[test]
    fn test_usage() {
        let mut wasm = WasmCards::from_wasm(
            &testing::wasm_guest_bytes("wasm_cards_guest").unwrap(),
            1_000_000,
        );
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
        let mut looping = WasmCards::from_wasm(
            &testing::wasm_guest_bytes("wasm_cards_guest").unwrap(),
            10_000,
        );
        looping.rule = String::from("test/loop-forever");
        assert!(
            load(&mut looping).is_err(),
            "out of fuel is refused, not a panic"
        );
        let mut broken = WasmCards::from_wasm(&[], 10);
        assert!(load(&mut broken).is_err(), "no module is refused");
    }
}
