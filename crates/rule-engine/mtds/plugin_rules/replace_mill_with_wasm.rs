use bevy::ecs::system::IntoSystem as _;
use bevy::prelude::{App, IntoScheduleConfigs, Update};

use crate::Rule;
use crate::events;
use crate::plugins;

pub fn replace_mill_with_wasm(
    rules: &mut plugins::PluginRules,
    wasm: &[u8],
    fuel: u64,
    rule: &str,
) {
    let wasm = wasm.to_owned();
    let rule = rule.to_owned();
    rules.changes.push(plugins::PluginChange::Replace {
        id: String::from("701.17a"),
        apply: Box::new(move |app: &mut App| {
            let mut guest = plugins::WasmRule::from_wasm_for_rule("701.17a", &wasm, fuel);
            guest.rule.clone_from(&rule);
            plugins::PluginRules::add_guest(app, guest);
            app.add_systems(
                Update,
                plugins::bevy_systems::mill_system::mill_system
                    .pipe(
                        plugins::bevy_systems::carry_events::carry_events::<
                            events::Mill,
                            (
                                magic_vocabulary::logic::Outcome,
                                Vec<plugins::PendingQuestion>,
                            ),
                        >,
                    )
                    .in_set(Rule("701.17a")),
            );
        }),
    });
}

#[cfg(test)]
mod tests {
    use crate::plugins::PluginRules;

    use super::replace_mill_with_wasm;

    #[test]
    fn test_usage() {
        let mut rules = PluginRules::default();
        replace_mill_with_wasm(&mut rules, &[], 10, "701.17a");
        assert_eq!(rules.changes.len(), 1);
    }
}
