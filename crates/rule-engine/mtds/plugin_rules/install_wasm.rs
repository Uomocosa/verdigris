use bevy::ecs::system::IntoSystem as _;
use bevy::prelude::App;

use magic_vocabulary::logic::Outcome;

use crate::events;
use crate::sdk;

const ADDED_SETS: &[(&str, &str)] = &[
    ("life", "added-life"),
    ("mill", "added-mill"),
    ("draw", "added-draw"),
    ("damage", "added-damage"),
    ("move-to-zone", "added-move-to-zone"),
    ("discard", "added-discard"),
    ("destroy", "added-destroy"),
    ("sacrifice", "added-sacrifice"),
];

pub fn install_wasm(
    app: &mut App,
    schedule: sdk::RuleSchedule,
    set: Option<&'static str>,
    guest_id: &str,
    event: &str,
) {
    let set = set.unwrap_or_else(|| {
        ADDED_SETS
            .iter()
            .find(|(known, _)| *known == event)
            .map_or("added-wasm-rule", |(_, added)| *added)
    });
    let guest = guest_id.to_owned();
    match event {
        "life" => sdk::PluginRules::add_to_schedule(
            app,
            schedule,
            sdk::WasmGuests::life_system_for(guest).pipe(
                sdk::bevy_systems::carry_life_changes::carry_life_changes::<(
                    Outcome,
                    Vec<sdk::PendingQuestion>,
                )>,
            ),
            set,
        ),
        "mill" => sdk::PluginRules::add_to_schedule(
            app,
            schedule,
            sdk::WasmGuests::system_for::<events::Mill>(guest).pipe(
                sdk::bevy_systems::carry_events::carry_events::<events::Mill, sdk::CarriedOutcome>,
            ),
            set,
        ),
        "draw" => sdk::PluginRules::add_to_schedule(
            app,
            schedule,
            sdk::WasmGuests::system_for::<events::Draw>(guest).pipe(
                sdk::bevy_systems::carry_events::carry_events::<events::Draw, sdk::CarriedOutcome>,
            ),
            set,
        ),
        "damage" => sdk::PluginRules::add_to_schedule(
            app,
            schedule,
            sdk::WasmGuests::system_for::<events::DealDamage>(guest).pipe(
                sdk::bevy_systems::carry_events::carry_events::<
                    events::DealDamage,
                    sdk::CarriedOutcome,
                >,
            ),
            set,
        ),
        "move-to-zone" => sdk::PluginRules::add_to_schedule(
            app,
            schedule,
            sdk::WasmGuests::system_for::<events::MoveToZone>(guest).pipe(
                sdk::bevy_systems::carry_events::carry_events::<
                    events::MoveToZone,
                    sdk::CarriedOutcome,
                >,
            ),
            set,
        ),
        "discard" => {
            sdk::PluginRules::add_to_schedule(
                app,
                schedule,
                sdk::WasmGuests::system_for::<events::Discard>(guest).pipe(
                    sdk::bevy_systems::carry_events::carry_events::<
                        events::Discard,
                        sdk::CarriedOutcome,
                    >,
                ),
                set,
            );
        }
        "destroy" => {
            sdk::PluginRules::add_to_schedule(
                app,
                schedule,
                sdk::WasmGuests::system_for::<events::Destroy>(guest).pipe(
                    sdk::bevy_systems::carry_events::carry_events::<
                        events::Destroy,
                        sdk::CarriedOutcome,
                    >,
                ),
                set,
            );
        }
        "sacrifice" => sdk::PluginRules::add_to_schedule(
            app,
            schedule,
            sdk::WasmGuests::system_for::<events::Sacrifice>(guest).pipe(
                sdk::bevy_systems::carry_events::carry_events::<
                    events::Sacrifice,
                    sdk::CarriedOutcome,
                >,
            ),
            set,
        ),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
    use bevy::prelude::{App, Update};

    use crate::Rule;
    use crate::sdk;

    use super::install_wasm;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        app.init_resource::<sdk::WasmGuests>();
        install_wasm(
            &mut app,
            sdk::RuleSchedule::Update,
            Some("701.17a"),
            "701.17a",
            "mill",
        );
        assert!(matches!(
            app.remove_systems_in_set(Update, Rule("701.17a"), RemoveSystemsOnly),
            Ok(count) if count > 0
        ));
    }
}
