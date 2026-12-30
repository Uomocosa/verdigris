use bevy::ecs::system::IntoSystem;
use bevy::prelude::{App, IntoScheduleConfigs, Update};

use crate::Rule;
use crate::events;
use crate::sdk;

pub fn replace_mill_with_wasm(rules: &mut sdk::PluginRules, wasm: &[u8], fuel: u64, switch: u32) {
    let wasm = wasm.to_owned();
    rules.changes.push(sdk::PluginChange::Replace {
        id: String::from("701.17a"),
        apply: Box::new(move |app: &mut App| {
            app.insert_resource(sdk::WasmMill::from_wasm(&wasm, fuel, switch));
            app.add_systems(
                Update,
                sdk::bevy_systems::mill_system::mill_system
                    .pipe(
                        sdk::bevy_systems::carry_events::carry_events::<
                            events::Mill,
                            magic_vocabulary::logic::Outcome,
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
    use magic_vocabulary::logic::Outcome;

    use super::replace_mill_with_wasm;

    #[test]
    fn test_usage() {
        let mut rules = PluginRules::default();
        replace_mill_with_wasm(&mut rules, &[], 10, 0);
        assert_eq!(rules.changes.len(), 1);
        let _ = Outcome::nothing();
    }
}
