use std::collections::HashMap;

use crate::sdk;

pub fn from_wasm(wasm: &[u8], fuel: u64, switch: u32) -> sdk::WasmMill {
    let mut config = wasmi::Config::default();
    config.consume_fuel(true);
    let engine = wasmi::Engine::new(&config);
    let (module, errors) = match wasmi::Module::new(&engine, wasm) {
        Ok(module) => (Some(module), Vec::new()),
        Err(error) => (
            None,
            vec![format!("701.17a wasm rule: loading the module: {error}")],
        ),
    };
    sdk::WasmMill {
        module,
        fuel,
        switch,
        handle_by_player: HashMap::new(),
        player_by_handle: HashMap::new(),
        next_handle: 1,
        name_budget_left: 1_024,
        errors,
    }
}

#[cfg(test)]
mod tests {
    use crate::sdk::WasmMill;

    use super::from_wasm;

    #[test]
    fn test_usage() {
        let wasm = from_wasm(&[], 10, 0);
        assert!(wasm.module.is_none());
        assert_eq!(wasm.errors.len(), 1);
        assert!(wasm.errors.first().is_some_and(|error| error.contains("701.17a")));
        let _ = WasmMill::from_wasm(&[], 10, 0);
    }
}
