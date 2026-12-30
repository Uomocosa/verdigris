use bevy::prelude::{App, IntoScheduleConfigs, Update};

use crate::Rule;
use crate::RuleSet;
use crate::actions;
use crate::comprehensive_rules;

pub fn add_turn_end_systems(app: &mut App) {
    app.add_systems(
        Update,
        (
            actions::bevy_systems::show_asks::show_asks,
            comprehensive_rules::r500_3_r503_1_step_without_priority_ends::r500_3_r503_1_step_without_priority_ends().in_set(Rule("500.3")),
        )
            .chain()
            .in_set(RuleSet::TurnEnd),
    );
    app.add_systems(
        Update,
        actions::bevy_systems::refresh_legal_actions::refresh_legal_actions.after(RuleSet::TurnEnd),
    );
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
    use bevy::prelude::{App, Schedule, Update};

    use crate::Rule;

    use super::add_turn_end_systems;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        add_turn_end_systems(&mut app);

        assert_eq!(app.get_schedule(Update).map(Schedule::systems_len), Some(4));
        assert!(matches!(
            app.remove_systems_in_set(Update, Rule("500.3"), RemoveSystemsOnly),
            Ok(count) if count > 0
        ));
    }
}
