use bevy::ecs::system::IntoSystem as _;
use bevy::prelude::{App, IntoScheduleConfigs, Update};

use crate::Rule;
use crate::events;
use crate::sdk;

pub fn replace_mill_with_wasm(rules: &mut sdk::PluginRules, wasm: &[u8], fuel: u64, switch: u32) {
    let wasm = wasm.to_owned();
    rules.changes.push(sdk::PluginChange::Replace {
        id: String::from("701.17a"),
        apply: Box::new(move |app: &mut App| {
            sdk::PluginRules::add_guest(
                app,
                sdk::WasmRule::from_wasm_for_rule("701.17a", &wasm, fuel, switch),
            );
            app.add_systems(
                Update,
                sdk::bevy_systems::mill_system::mill_system
                    .pipe(
                        sdk::bevy_systems::carry_events::carry_events::<
                            events::Mill,
                            (magic_vocabulary::logic::Outcome, Vec<sdk::PendingQuestion>),
                        >,
                    )
                    .in_set(Rule("701.17a")),
            );
        }),
    });
}

#[cfg(test)]
mod tests {
    use crate::sdk::PluginRules;

    use super::replace_mill_with_wasm;

    #[test]
    fn test_usage() {
        let mut rules = PluginRules::default();
        replace_mill_with_wasm(&mut rules, &[], 10, 0);
        assert_eq!(rules.changes.len(), 1);
    }
}
