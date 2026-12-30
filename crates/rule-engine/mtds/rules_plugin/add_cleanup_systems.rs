use bevy::prelude::{App, IntoScheduleConfigs, Update};

use crate::Rule;
use crate::RuleSet;
use crate::comprehensive_rules;
use crate::datalog;
use crate::turns;

pub fn add_cleanup_systems(app: &mut App) {
    app.init_resource::<turns::CleanupReentry>();
    app.add_systems(
        Update,
        (
            comprehensive_rules::r514_1_cleanup_discard::r514_1_cleanup_discard()
                .in_set(Rule("514.1")),
            comprehensive_rules::r514_2_cleanup_step::r514_2_cleanup_step().in_set(Rule("514.2")),
            comprehensive_rules::r514_3a_cleanup_reentry::r514_3a_cleanup_reentry()
                .in_set(Rule("514.3a")),
            comprehensive_rules::r702_171b_saddled::r702_171b_saddled().in_set(Rule("702.171b")),
            datalog::bevy_systems::compile_rules::compile_rules,
        )
            .chain()
            .in_set(RuleSet::Cleanup),
    );
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
    use bevy::prelude::{App, Schedule, Update};

    use crate::Rule;

    use super::add_cleanup_systems;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        add_cleanup_systems(&mut app);

        assert_eq!(app.get_schedule(Update).map(Schedule::systems_len), Some(6));
        assert!(matches!(
            app.remove_systems_in_set(Update, Rule("514.1"), RemoveSystemsOnly),
            Ok(count) if count > 0
        ));
    }
}
