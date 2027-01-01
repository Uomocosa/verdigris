use bevy::ecs::system::IntoSystem as _;
use bevy::prelude::{App, In};

use crate::events;
use crate::plugins;
use crate::rules;

pub fn install_game_and_events_wasm(
    app: &mut App,
    schedule: plugins::RuleSchedule,
    set: &'static str,
    guest_id: &str,
    cause: &'static str,
    event: &str,
) {
    match event {
        "damage" => {
            let guest = guest_id.to_owned();
            let carried = plugins::WasmGuests::system_for::<events::DealDamage>(guest).pipe(
                move |In(out): In<plugins::CarriedOutcome>, mut actor: plugins::Actor| {
                    actor.carry_outcome(out, rules::EventId(cause));
                },
            );
            plugins::PluginRules::add_to_schedule(app, schedule, carried, set);
        }
        _ => {
            bevy::log::trace!(target: "verdigris::plugin", guest_id, event, cause, "a game-and-events wasm rule for this event is not installed");
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
    use bevy::prelude::{App, Update};

    use crate::Rule;
    use crate::plugins;

    use super::install_game_and_events_wasm;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        app.init_resource::<plugins::WasmGuests>();
        install_game_and_events_wasm(
            &mut app,
            plugins::RuleSchedule::Update,
            "120.3c",
            "120.3c",
            "120.3c/damage-to-a-planeswalker",
            "damage",
        );
        assert!(matches!(
            app.remove_systems_in_set(Update, Rule("120.3c"), RemoveSystemsOnly),
            Ok(count) if count > 0
        ));
    }
}
