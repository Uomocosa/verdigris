use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::schedule::ScheduleConfigs;
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{App, Plugin};

use crate::plugins;

pub struct RulesPlugin;

#[atomic_delegates]
impl Plugin for RulesPlugin {
    fn build(&self, app: &mut App) {}
}

#[atomic_delegates]
impl RulesPlugin {
    pub fn register_messages_and_resources(app: &mut App) {}

    pub fn register_resources(app: &mut App) {}

    pub fn configure_schedule_sets(app: &mut App) {}

    pub fn add_layers_systems(app: &mut App) {}

    pub fn add_turn_systems(app: &mut App) {}

    pub fn add_priority_action_systems(app: &mut App) {}

    pub fn add_state_based_systems(app: &mut App) {}

    pub fn add_last_known_systems(app: &mut App) {}

    pub fn add_step_end_systems(app: &mut App) {}

    pub fn add_step_started_systems(app: &mut App) {}

    pub fn add_cleanup_systems(app: &mut App) {}

    pub fn add_turn_end_systems(app: &mut App) {}

    pub fn apply_plugins(
        app: &mut App,
        plugins: &[plugins::Plugin],
    ) -> Result<(), plugins::ApplyError> {
    }
}

#[rustfmt::skip]
impl RulesPlugin {
    pub fn add_resolution_systems(app: &mut App) { Self::resolution_pipeline(app) }
}

#[atomic_delegates]
impl RulesPlugin {
    pub(crate) fn resolution_pipeline(app: &mut App) {}

    #[must_use]
    pub(crate) fn resolution_setup_pipeline() -> ScheduleConfigs<ScheduleSystem> {}

    #[must_use]
    pub(crate) fn resolution_actions_pipeline() -> ScheduleConfigs<ScheduleSystem> {}

    pub(crate) fn settle_pipeline(app: &mut App) {}
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{App, Entity, Update};
    use magic_vocabulary::events::DealDamage;
    use magic_vocabulary::logic::Outcome;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use crate::Attempt;
    use crate::Resolve;
    use crate::StateBasedActionsPerformed;
    use crate::actions;
    use crate::events;
    use crate::plugins::bevy_systems::game_and_events_rule::game_and_events_rule;

    use super::RulesPlugin;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        app.add_plugins(RulesPlugin);
        assert!(app.world().get_resource::<actions::PendingChoice>().is_some());
    }

    #[test]
    fn game_and_events_rule_calls_the_rule_only_when_it_hears_an_event() {
        let calls = Arc::new(AtomicUsize::new(0));
        let counting = calls.clone();
        let mut app = App::new();
        app.init_resource::<StateBasedActionsPerformed>();
        app.add_message::<Resolve<DealDamage>>();
        app.add_message::<Attempt<events::MoveToZone>>();
        app.add_message::<Attempt<events::LoseGame>>();
        app.add_message::<Attempt<events::LoseLife>>();
        app.add_message::<Attempt<events::GainLife>>();
        app.add_message::<Attempt<events::WinGame>>();
        app.add_message::<Attempt<events::RemoveCounters>>();
        app.add_message::<actions::Ask>();
        app.add_systems(
            Update,
            game_and_events_rule::<DealDamage, _, _>(
                move |_game, _events| {
                    counting.fetch_add(1, Ordering::SeqCst);
                    Outcome::nothing()
                },
                "test/game-and-events",
                "test",
            ),
        );
        app.update();
        assert_eq!(
            calls.load(Ordering::SeqCst),
            0,
            "an update without events does not call the rule"
        );
        app.world_mut().write_message(Resolve(DealDamage {
            source: Entity::PLACEHOLDER,
            recipient: Entity::PLACEHOLDER,
            amount: 1,
            cause: magic_vocabulary::terms::EventId("test/game-and-events"),
        }));
        app.update();
        assert_eq!(
            calls.load(Ordering::SeqCst),
            1,
            "an update with an event calls the rule once"
        );
        app.update();
        assert_eq!(
            calls.load(Ordering::SeqCst),
            1,
            "an outcome drops the held events, so the next update does not call the rule again"
        );
    }
}
