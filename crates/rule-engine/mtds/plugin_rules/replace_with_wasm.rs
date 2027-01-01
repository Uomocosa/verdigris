use bevy::prelude::App;

use crate::plugins;

pub fn replace_with_wasm(rules: &mut plugins::PluginRules, id: &str, wasm: &[u8], fuel: u64) {
    let placement = plugins::RulePlacement::of(id);
    let wasm = wasm.to_owned();
    let owned_id = id.to_owned();
    rules.changes.push(plugins::PluginChange::WasmReplace {
        id: id.to_owned(),
        apply: Box::new(move |app: &mut App| {
            let Some(placement) = placement else {
                return;
            };
            let Some((set, schedule)) = placement.places.first().copied() else {
                return;
            };
            plugins::PluginRules::add_guest(
                app,
                plugins::WasmRule::from_wasm_for_rule(&owned_id, &wasm, fuel),
            );
            match placement.carry {
                plugins::RuleCarry::Performed(event) => {
                    plugins::PluginRules::install_wasm(app, schedule, Some(set), &owned_id, event);
                }
                plugins::RuleCarry::StateBased(cause) => {
                    plugins::PluginRules::install_game_wasm(app, schedule, set, &owned_id, cause);
                }
                plugins::RuleCarry::GameAndEvents(cause, event) => {
                    plugins::PluginRules::install_game_and_events_wasm(
                        app, schedule, set, &owned_id, cause, event,
                    );
                }
                plugins::RuleCarry::AtStepStart(cause, step) => {
                    plugins::PluginRules::install_step_wasm(
                        app, schedule, set, &owned_id, cause, step,
                    );
                }
                plugins::RuleCarry::Generic => {
                    if let Some(cause) = placement.game_only_cause() {
                        plugins::PluginRules::install_game_wasm(
                            app, schedule, set, &owned_id, cause,
                        );
                    }
                }
            }
        }),
    });
}

#[cfg(test)]
mod tests {
    use crate::plugins::PluginRules;

    use super::replace_with_wasm;

    #[test]
    fn test_usage() {
        let mut rules = PluginRules::default();
        replace_with_wasm(&mut rules, "119.3", &[], 10);
        assert_eq!(rules.changes.len(), 1);
    }
}
