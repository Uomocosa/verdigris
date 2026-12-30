use bevy::prelude::{App, IntoScheduleConfigs, Update};

use crate::Rule;
use crate::RuleSet;
use crate::comprehensive_rules;

pub fn add_layers_systems(app: &mut App) {
    let between_sets: [(&str, &str, RuleSet, Option<RuleSet>); 8] = [
        (
            "611.3a/after-turn",
            "613.1/after-turn",
            RuleSet::Turn,
            Some(RuleSet::PriorityAction),
        ),
        (
            "611.3a/after-priority-action",
            "613.1/after-priority-action",
            RuleSet::PriorityAction,
            Some(RuleSet::Resolution),
        ),
        (
            "611.3a/after-resolution",
            "613.1/after-resolution",
            RuleSet::Resolution,
            Some(RuleSet::StateBased),
        ),
        (
            "611.3a/after-state-based",
            "613.1/after-state-based",
            RuleSet::StateBased,
            Some(RuleSet::StepEnd),
        ),
        (
            "611.3a/after-step-end",
            "613.1/after-step-end",
            RuleSet::StepEnd,
            Some(RuleSet::StepStarted),
        ),
        (
            "611.3a/after-step-started",
            "613.1/after-step-started",
            RuleSet::StepStarted,
            Some(RuleSet::Cleanup),
        ),
        (
            "611.3a/after-cleanup",
            "613.1/after-cleanup",
            RuleSet::Cleanup,
            Some(RuleSet::TurnEnd),
        ),
        (
            "611.3a/after-turn-end",
            "613.1/after-turn-end",
            RuleSet::TurnEnd,
            None,
        ),
    ];
    for (static_effects, layers, after, before) in between_sets {
        let systems = (
            comprehensive_rules::r611_3a_static_effects::r611_3a_static_effects
                .in_set(Rule(static_effects)),
            comprehensive_rules::r613_1_r613_4c_layers::r613_1_r613_4c_layers.in_set(Rule(layers)),
        );
        let systems = match before {
            Some(before) => systems.before(before),
            None => systems.into_configs(),
        };
        app.add_systems(Update, systems.after(after));
    }
    app.add_systems(
        Update,
        comprehensive_rules::r613_1b_control_changing_effects::r613_1b_control_changing_effects
            .in_set(Rule("613.1b"))
            .after(RuleSet::TurnEnd),
    );
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
    use bevy::prelude::{App, Schedule, Update};

    use crate::Rule;

    use super::add_layers_systems;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        add_layers_systems(&mut app);

        assert_eq!(
            app.get_schedule(Update).map(Schedule::systems_len),
            Some(17)
        );
        assert!(matches!(
            app.remove_systems_in_set(Update, Rule("611.3a/after-turn"), RemoveSystemsOnly),
            Ok(1)
        ));
        assert!(matches!(
            app.remove_systems_in_set(Update, Rule("613.1b"), RemoveSystemsOnly),
            Ok(1)
        ));
    }
}
