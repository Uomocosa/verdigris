use crate::plugins;

pub fn from_wasm(wasm: &[u8], fuel: u64, switch: u32) -> plugins::WasmCards {
    let (module, errors) = plugins::WasmGuest::load_module(wasm, "wasm cards");
    plugins::WasmCards {
        module,
        fuel,
        switch,
        name_budget_left: 1_024,
        errors,
    }
}

#[cfg(test)]
mod tests {
    use crate::plugins::WasmCards;

    use super::from_wasm;

    #[test]
    fn test_usage() {
        let wasm = from_wasm(&[], 10, 0);
        assert!(wasm.module.is_none());
        assert_eq!(wasm.errors.len(), 1);
        assert!(wasm.errors.first().is_some_and(|error| error.contains("wasm cards")));
        let _ = WasmCards::from_wasm(&[], 10, 0);
    }
}
