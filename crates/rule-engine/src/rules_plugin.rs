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
    use bevy::prelude::App;

    use crate::actions;

    use super::RulesPlugin;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        app.add_plugins(RulesPlugin);
        assert!(app.world().get_resource::<actions::PendingChoice>().is_some());
    }
}
