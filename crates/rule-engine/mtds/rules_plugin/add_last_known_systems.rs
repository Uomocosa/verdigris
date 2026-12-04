use bevy::prelude::{App, IntoScheduleConfigs, Update};

use crate::RuleSet;
use crate::StateBasedActions;
use crate::comprehensive_rules;
use crate::zones;

pub fn add_last_known_systems(app: &mut App) {
    app.init_resource::<zones::LastKnownBeforeStateBasedActions>();
    app.add_systems(
        StateBasedActions,
        (
            zones::bevy_systems::freeze_last_known_after_state_based_actions::freeze_last_known_after_state_based_actions,
            zones::bevy_systems::snapshot_last_known_before_state_based_actions::snapshot_last_known_before_state_based_actions,
        )
            .chain()
            .before(comprehensive_rules::r611_3a_static_effects::r611_3a_static_effects),
    );
    app.add_systems(
        Update,
        zones::bevy_systems::freeze_last_known::freeze_last_known.before(RuleSet::Turn),
    );
    app.add_systems(
        Update,
        zones::bevy_systems::freeze_last_known::freeze_last_known.before(RuleSet::StateBased),
    );
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{App, Schedule, Update};

    use crate::StateBasedActions;

    use super::add_last_known_systems;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        add_last_known_systems(&mut app);

        assert_eq!(app.get_schedule(Update).map(Schedule::systems_len), Some(2));
        assert_eq!(
            app.get_schedule(StateBasedActions).map(Schedule::systems_len),
            Some(2)
        );
    }
}
