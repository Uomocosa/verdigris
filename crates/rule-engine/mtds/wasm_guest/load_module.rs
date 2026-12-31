pub fn load_module(wasm: &[u8], what: &str) -> (Option<wasmi::Module>, Vec<String>) {
    let mut config = wasmi::Config::default();
    config.consume_fuel(true);
    let engine = wasmi::Engine::new(&config);
    match wasmi::Module::new(&engine, wasm) {
        Ok(module) => (Some(module), Vec::new()),
        Err(error) => (None, vec![format!("{what}: loading the module: {error}")]),
    }
}

#[cfg(test)]
mod tests {
    use crate::plugins::WasmGuest;

    use super::load_module;

    #[test]
    fn test_usage() {
        let (module, errors) = load_module(&[], "wasm cards");
        assert!(module.is_none());
        assert_eq!(errors.len(), 1);
        assert!(errors.first().is_some_and(|error| error.contains("wasm cards")));
        let _ = WasmGuest::load_module(&[], "wasm cards");
    }
}
