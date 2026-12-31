use bevy::ecs::system::IntoSystem as _;
use bevy::prelude::{App, In, IntoScheduleConfigs, Update};

use crate::Rule;
use crate::RuleSet;
use crate::plugins;
use crate::rules;

pub fn install_step_wasm(
    app: &mut App,
    schedule: plugins::RuleSchedule,
    set: &'static str,
    guest_id: &str,
    cause: &'static str,
    step: magic_vocabulary::logic::Step,
) {
    let guest = guest_id.to_owned();
    let carried = plugins::WasmGuests::step_system_for(guest, rules::EventId(cause), step).pipe(
        move |In(out): In<plugins::CarriedOutcome>, mut actor: plugins::Actor| {
            actor.carry_outcome(out, rules::EventId(cause));
        },
    );
    match schedule {
        plugins::RuleSchedule::Update => {
            app.add_systems(
                Update,
                carried.in_set(Rule(set)).in_set(RuleSet::StepStarted),
            );
        }
        plugins::RuleSchedule::StateBasedActions
        | plugins::RuleSchedule::SettleEvents
        | plugins::RuleSchedule::TriggerStack => {
            plugins::PluginRules::add_to_schedule(app, schedule, carried, set);
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
    use bevy::prelude::{App, Update};

    use crate::Rule;
    use crate::plugins;

    use super::install_step_wasm;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        app.init_resource::<plugins::WasmGuests>();
        install_step_wasm(
            &mut app,
            plugins::RuleSchedule::Update,
            "507.1",
            "507.1",
            "507.1",
            magic_vocabulary::logic::Step::BeginningOfCombat,
        );
        assert!(matches!(
            app.remove_systems_in_set(Update, Rule("507.1"), RemoveSystemsOnly),
            Ok(count) if count > 0
        ));
    }
}
