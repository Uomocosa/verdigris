use bevy::prelude::App;

use crate::plugins;

pub fn add_with_wasm(rules: &mut plugins::PluginRules, event: &str, wasm: &[u8], fuel: u64) {
    let wasm = wasm.to_owned();
    let owned_event = event.to_owned();
    rules.changes.push(plugins::PluginChange::AddWithWasm {
        event: event.to_owned(),
        apply: Box::new(move |app: &mut App| {
            let guest_id = format!("added:{owned_event}");
            plugins::PluginRules::add_guest(
                app,
                plugins::WasmRule::from_wasm_for_rule(&guest_id, &wasm, fuel, 0),
            );
            plugins::PluginRules::install_wasm(
                app,
                plugins::RuleSchedule::StateBasedActions,
                None,
                &guest_id,
                &owned_event,
            );
        }),
    });
}

#[cfg(test)]
mod tests {
    use crate::plugins::PluginRules;

    use super::add_with_wasm;

    #[test]
    fn test_usage() {
        let mut rules = PluginRules::default();
        add_with_wasm(&mut rules, "life", &[], 10);
        assert_eq!(rules.changes.len(), 1);
    }
}
