use bevy::ecs::system::IntoSystem as _;
use bevy::prelude::{App, In};

use crate::rules;
use crate::sdk;

pub fn install_game_wasm(
    app: &mut App,
    schedule: sdk::RuleSchedule,
    set: &'static str,
    guest_id: &str,
    cause: &'static str,
) {
    let guest = guest_id.to_owned();
    let carried = sdk::WasmGuests::game_system_for(guest, rules::EventId(cause)).pipe(
        move |In(out): In<sdk::CarriedOutcome>, mut actor: sdk::Actor| {
            actor.carry_outcome(out, rules::EventId(cause));
        },
    );
    sdk::PluginRules::add_to_schedule(app, schedule, carried, set);
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
    use bevy::prelude::{App, Update};

    use crate::Rule;
    use crate::sdk;

    use super::install_game_wasm;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        app.init_resource::<sdk::WasmGuests>();
        install_game_wasm(
            &mut app,
            sdk::RuleSchedule::Update,
            "x",
            "704.5j",
            "704.5j/legend-rule",
        );
        assert!(matches!(
            app.remove_systems_in_set(Update, Rule("x"), RemoveSystemsOnly),
            Ok(count) if count > 0
        ));
    }
}
