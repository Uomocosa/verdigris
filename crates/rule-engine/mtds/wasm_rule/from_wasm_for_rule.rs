use std::collections::HashMap;

use crate::plugins;

pub fn from_wasm_for_rule(id: &str, wasm: &[u8], fuel: u64, switch: u32) -> plugins::WasmRule {
    let (module, errors) = plugins::WasmGuest::load_module(wasm, &format!("{id} wasm rule"));
    plugins::WasmRule {
        id: id.to_owned(),
        module,
        fuel,
        switch,
        handle_by_player: HashMap::new(),
        player_by_handle: HashMap::new(),
        next_handle: 1,
        name_budget_left: 1_024,
        last_questions: Vec::new(),
        errors,
    }
}

#[cfg(test)]
mod tests {
    use crate::plugins::WasmRule;

    use super::from_wasm_for_rule;

    #[test]
    fn test_usage() {
        let wasm = from_wasm_for_rule("119.3", &[], 10, 0);
        assert!(wasm.module.is_none());
        assert_eq!(wasm.id, "119.3");
        assert!(wasm.errors.first().is_some_and(|error| error.contains("119.3")));
        let _ = WasmRule::from_wasm_for_rule("119.3", &[], 10, 0);
    }
}
