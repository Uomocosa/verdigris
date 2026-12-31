use bevy::ecs::system::IntoSystem as _;
use bevy::prelude::{App, In};

use crate::plugins;
use crate::rules;

pub fn install_game_wasm(
    app: &mut App,
    schedule: plugins::RuleSchedule,
    set: &'static str,
    guest_id: &str,
    cause: &'static str,
) {
    let guest = guest_id.to_owned();
    let carried = plugins::WasmGuests::game_system_for(guest, rules::EventId(cause)).pipe(
        move |In(out): In<plugins::CarriedOutcome>, mut actor: plugins::Actor| {
            actor.carry_outcome(out, rules::EventId(cause));
        },
    );
    plugins::PluginRules::add_to_schedule(app, schedule, carried, set);
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
    use bevy::prelude::{App, Update};

    use crate::Rule;
    use crate::plugins;

    use super::install_game_wasm;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        app.init_resource::<plugins::WasmGuests>();
        install_game_wasm(
            &mut app,
            plugins::RuleSchedule::Update,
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
