use bevy::ecs::system::IntoSystem as _;
use bevy::prelude::App;

use magic_vocabulary::logic::Outcome;

use crate::events;
use crate::plugins;

const ADDED_SETS: &[(&str, &str)] = &[
    ("life", "added-life"),
    ("mill", "added-mill"),
    ("draw", "added-draw"),
    ("damage", "added-damage"),
    ("move-to-zone", "added-move-to-zone"),
    ("discard", "added-discard"),
    ("destroy", "added-destroy"),
    ("sacrifice", "added-sacrifice"),
    ("tap", "added-tap"),
    ("untap", "added-untap"),
];

pub fn install_wasm(
    app: &mut App,
    schedule: plugins::RuleSchedule,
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
        "life" => plugins::PluginRules::add_to_schedule(
            app,
            schedule,
            plugins::WasmGuests::life_system_for(guest).pipe(
                plugins::bevy_systems::carry_life_changes::carry_life_changes::<(
                    Outcome,
                    Vec<plugins::PendingQuestion>,
                )>(),
            ),
            set,
        ),
        "mill" => plugins::PluginRules::add_event_wasm::<events::Mill>(app, schedule, set, guest),
        "draw" => plugins::PluginRules::add_event_wasm::<events::Draw>(app, schedule, set, guest),
        "damage" => {
            plugins::PluginRules::add_event_wasm::<events::DealDamage>(app, schedule, set, guest);
        }
        "move-to-zone" => {
            plugins::PluginRules::add_event_wasm::<events::MoveToZone>(app, schedule, set, guest);
        }
        "discard" => {
            plugins::PluginRules::add_event_wasm::<events::Discard>(app, schedule, set, guest);
        }
        "destroy" => {
            plugins::PluginRules::add_event_wasm::<events::Destroy>(app, schedule, set, guest);
        }
        "tap" => plugins::PluginRules::add_after_tap(
            app,
            schedule,
            plugins::WasmGuests::system_for::<events::Tap>(guest).pipe(
                plugins::bevy_systems::carry_taps_untaps::carry_taps_untaps::<
                    events::Tap,
                    plugins::CarriedOutcome,
                    _,
                >(|tap: &events::Tap| tap.permanent, false),
            ),
            set,
        ),
        "untap" => plugins::PluginRules::add_after_untap(
            app,
            schedule,
            plugins::WasmGuests::system_for::<events::Untap>(guest).pipe(
                plugins::bevy_systems::carry_taps_untaps::carry_taps_untaps::<
                    events::Untap,
                    plugins::CarriedOutcome,
                    _,
                >(|untap: &events::Untap| untap.permanent, true),
            ),
            set,
        ),
        "sacrifice" => {
            plugins::PluginRules::add_event_wasm::<events::Sacrifice>(app, schedule, set, guest);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
    use bevy::prelude::{App, Update};

    use crate::Rule;
    use crate::plugins;

    use super::install_wasm;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        app.init_resource::<plugins::WasmGuests>();
        install_wasm(
            &mut app,
            plugins::RuleSchedule::Update,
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
