use bevy::prelude::App;

use crate::sdk;

pub fn replace_with_wasm(rules: &mut sdk::PluginRules, id: &str, wasm: &[u8], fuel: u64) {
    let placement = sdk::RulePlacement::of(id);
    let wasm = wasm.to_owned();
    let owned_id = id.to_owned();
    rules.changes.push(sdk::PluginChange::WasmReplace {
        id: id.to_owned(),
        apply: Box::new(move |app: &mut App| {
            let Some(placement) = placement else {
                return;
            };
            let Some((set, schedule)) = placement.places.first().copied() else {
                return;
            };
            sdk::PluginRules::add_guest(
                app,
                sdk::WasmRule::from_wasm_for_rule(&owned_id, &wasm, fuel, 0),
            );
            match placement.carry {
                sdk::RuleCarry::Performed(event) => {
                    sdk::PluginRules::install_wasm(app, schedule, Some(set), &owned_id, event);
                }
                sdk::RuleCarry::StateBased(cause) => {
                    sdk::PluginRules::install_game_wasm(app, schedule, set, &owned_id, cause);
                }
                sdk::RuleCarry::Generic => {}
            }
        }),
    });
}

#[cfg(test)]
mod tests {
    use crate::sdk::PluginRules;

    use super::replace_with_wasm;

    #[test]
    fn test_usage() {
        let mut rules = PluginRules::default();
        replace_with_wasm(&mut rules, "119.3", &[], 10);
        assert_eq!(rules.changes.len(), 1);
    }
}
