use bevy::ecs::system::IntoSystem as _;
use bevy::prelude::App;

use crate::plugins;

pub fn add_event_wasm<E>(
    app: &mut App,
    schedule: plugins::RuleSchedule,
    set: &'static str,
    guest: String,
) where
    E: magic_vocabulary::logic::event::Event
        + magic_vocabulary::logic::EventArgs
        + Clone
        + Send
        + Sync
        + 'static,
{
    plugins::PluginRules::add_to_schedule(
        app,
        schedule,
        plugins::WasmGuests::system_for::<E>(guest).pipe(
            plugins::bevy_systems::carry_events::carry_events::<E, plugins::CarriedOutcome>(),
        ),
        set,
    );
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
    use bevy::prelude::{App, Update};

    use crate::Rule;
    use crate::events;
    use crate::plugins;

    use super::add_event_wasm;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        app.init_resource::<plugins::WasmGuests>();
        add_event_wasm::<events::Mill>(
            &mut app,
            plugins::RuleSchedule::Update,
            "701.17a",
            String::from("701.17a"),
        );
        assert!(matches!(
            app.remove_systems_in_set(Update, Rule("701.17a"), RemoveSystemsOnly),
            Ok(count) if count > 0
        ));
    }
}
