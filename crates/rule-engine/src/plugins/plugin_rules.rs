use crate::rules::bevy_systems::trace_resolve::trace_resolve;
use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::system::IntoSystem;
use bevy::prelude::App;
use derive_more::{Deref, DerefMut};

use crate::events;
use crate::plugins;
use crate::plugins::traits::into_outcome::IntoOutcome;
use crate::{Rule, SettleEvents, StateBasedActions, TriggerStack};

#[derive(Default, Deref, DerefMut)]
pub struct PluginRules {
    pub changes: Vec<plugins::PluginChange>,
}

#[atomic_delegates]
impl PluginRules {
    pub fn replace<S, Out, Marker>(&mut self, id: &str, system: S)
    where
        S: IntoSystem<(), Out, Marker> + Send + 'static,
        Out: IntoOutcome + Send + Sync + 'static,
    {
    }

    pub fn add<S, Out, Marker>(&mut self, system: S)
    where
        S: IntoSystem<(), Out, Marker> + Send + 'static,
        Out: IntoOutcome + Send + Sync + 'static,
    {
    }

    pub fn replace_mill_with_wasm(&mut self, wasm: &[u8], fuel: u64, rule: &str) {}

    pub fn replace_with_wasm(&mut self, id: &str, wasm: &[u8], fuel: u64) {}

    pub fn add_with_wasm(&mut self, event: &str, wasm: &[u8], fuel: u64) {}
}

#[rustfmt::skip]
impl PluginRules {
    pub fn remove(&mut self, id: &str) { self.changes.push(plugins::PluginChange::Remove { id: id.to_owned() }); }
}

#[atomic_delegates]
impl PluginRules {
    pub(crate) fn add_guest(app: &mut App, guest: plugins::WasmRule) {}

    pub(crate) fn install_wasm(
        app: &mut App,
        schedule: plugins::RuleSchedule,
        set: Option<&'static str>,
        guest_id: &str,
        event: &str,
    ) {
    }

    pub(crate) fn add_event_wasm<E>(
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
    }

    pub(crate) fn carry_tap<S, Out, Marker>(
        app: &mut App,
        schedule: plugins::RuleSchedule,
        set: &'static str,
        system: S,
    ) where
        S: IntoSystem<(), Out, Marker> + Send + 'static,
        Out: IntoOutcome + Send + Sync + 'static,
    {
    }

    pub(crate) fn carry_untap<S, Out, Marker>(
        app: &mut App,
        schedule: plugins::RuleSchedule,
        set: &'static str,
        system: S,
    ) where
        S: IntoSystem<(), Out, Marker> + Send + 'static,
        Out: IntoOutcome + Send + Sync + 'static,
    {
    }

    pub(crate) fn install_game_wasm(
        app: &mut App,
        schedule: plugins::RuleSchedule,
        set: &'static str,
        guest_id: &str,
        cause: &'static str,
    ) {
    }

    pub(crate) fn install_game_and_events_wasm(
        app: &mut App,
        schedule: plugins::RuleSchedule,
        set: &'static str,
        guest_id: &str,
        cause: &'static str,
        event: &str,
    ) {
    }

    pub(crate) fn install_step_wasm(
        app: &mut App,
        schedule: plugins::RuleSchedule,
        set: &'static str,
        guest_id: &str,
        cause: &'static str,
        step: magic_vocabulary::logic::Step,
    ) {
    }
}

impl PluginRules {
    pub(crate) fn add_to_schedule<C, M>(
        app: &mut App,
        schedule: plugins::RuleSchedule,
        system: C,
        set: &'static str,
    ) where
        C: bevy::ecs::schedule::IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, M>,
    {
        match schedule {
            plugins::RuleSchedule::Update => {
                app.add_systems(bevy::prelude::Update, system.in_set(Rule(set)));
            }
            plugins::RuleSchedule::StateBasedActions => {
                app.add_systems(StateBasedActions, system.in_set(Rule(set)));
            }
            plugins::RuleSchedule::SettleEvents => {
                app.add_systems(SettleEvents, system.in_set(Rule(set)));
            }
            plugins::RuleSchedule::TriggerStack => {
                app.add_systems(TriggerStack, system.in_set(Rule(set)));
            }
        }
    }

    pub(crate) fn add_after_untap<C, M>(
        app: &mut App,
        schedule: plugins::RuleSchedule,
        system: C,
        set: &'static str,
    ) where
        C: bevy::ecs::schedule::IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, M>,
    {
        let after = system.after(trace_resolve::<events::Untap>);
        Self::add_to_schedule(app, schedule, after, set);
    }

    pub(crate) fn add_after_tap<C, M>(
        app: &mut App,
        schedule: plugins::RuleSchedule,
        system: C,
        set: &'static str,
    ) where
        C: bevy::ecs::schedule::IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, M>,
    {
        let after = system.after(trace_resolve::<events::Tap>);
        Self::add_to_schedule(app, schedule, after, set);
    }

    pub(crate) fn carry_performed<S, Out, Marker>(
        app: &mut App,
        schedule: plugins::RuleSchedule,
        set: &'static str,
        system: S,
        event: &str,
    ) where
        S: IntoSystem<(), Out, Marker> + Send + 'static,
        Out: IntoOutcome + Send + Sync + 'static,
    {
        match event {
            "life" => Self::add_to_schedule(
                app,
                schedule,
                system.pipe(plugins::bevy_systems::carry_life_changes::carry_life_changes::<Out>()),
                set,
            ),
            "mill" => Self::add_to_schedule(
                app,
                schedule,
                system.pipe(plugins::bevy_systems::carry_events::carry_events::<
                    events::Mill,
                    Out,
                >()),
                set,
            ),
            "draw" => Self::add_to_schedule(
                app,
                schedule,
                system.pipe(plugins::bevy_systems::carry_events::carry_events::<
                    events::Draw,
                    Out,
                >()),
                set,
            ),
            "damage" => Self::add_to_schedule(
                app,
                schedule,
                system.pipe(plugins::bevy_systems::carry_events::carry_events::<
                    events::DealDamage,
                    Out,
                >()),
                set,
            ),
            "move-to-zone" => Self::add_to_schedule(
                app,
                schedule,
                system.pipe(plugins::bevy_systems::carry_events::carry_events::<
                    events::MoveToZone,
                    Out,
                >()),
                set,
            ),
            "discard" => Self::add_to_schedule(
                app,
                schedule,
                system.pipe(plugins::bevy_systems::carry_events::carry_events::<
                    events::Discard,
                    Out,
                >()),
                set,
            ),
            "destroy" => Self::add_to_schedule(
                app,
                schedule,
                system.pipe(plugins::bevy_systems::carry_events::carry_events::<
                    events::Destroy,
                    Out,
                >()),
                set,
            ),
            "tap" => Self::carry_tap(app, schedule, set, system),
            "untap" => Self::carry_untap(app, schedule, set, system),
            "sacrifice" => Self::add_to_schedule(
                app,
                schedule,
                system.pipe(plugins::bevy_systems::carry_events::carry_events::<
                    events::Sacrifice,
                    Out,
                >()),
                set,
            ),
            _ => Self::add_to_schedule(
                app,
                schedule,
                system.pipe(plugins::bevy_systems::carry_state_based::carry_state_based::<Out>),
                set,
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::plugins::{Events, PluginRules};
    use magic_vocabulary::logic::Outcome;

    #[test]
    fn test_usage() {
        fn mill_into_exile(_events: Events) -> Outcome {
            Outcome::nothing()
        }
        fn no_changes(_rules: &mut PluginRules) {}
        let mut rules = PluginRules::default();
        rules.replace("701.17a", mill_into_exile);
        rules.add(mill_into_exile);
        rules.remove("704.5j");
        rules.replace_mill_with_wasm(&[], 10, "701.17a");
        rules.replace_with_wasm("119.3", &[], 10);
        rules.add_with_wasm("life", &[], 10);
        assert_eq!(rules.changes.len(), 6);
        no_changes(&mut PluginRules::default());
    }
}
