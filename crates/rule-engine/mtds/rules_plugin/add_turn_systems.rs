use bevy::prelude::{App, IntoScheduleConfigs, Update};

use crate::Rule;
use crate::RuleSet;
use crate::actions;
use crate::comprehensive_rules;
use crate::events;
use crate::hooks;
use crate::rules;

pub fn add_turn_systems(app: &mut App) {
    app.add_systems(
        Update,
        (
            comprehensive_rules::r103_6_opening_hand_actions::r103_6_opening_hand_actions()
                .in_set(Rule("103.6")),
            hooks::bevy_systems::hook_cards::hook_cards::<events::OpeningHandAction>
                .in_set(Rule("103.6")),
            rules::bevy_systems::show_may::show_may::<rules::Hooked<events::OpeningHandAction>>
                .in_set(Rule("103.6")),
            actions::bevy_systems::answer_asks::answer_asks.in_set(Rule("103.6")),
            hooks::bevy_systems::answer_may::answer_may::<rules::Hooked<events::OpeningHandAction>>
                .in_set(Rule("103.6")),
            rules::bevy_systems::hooks_done::hooks_done::<events::OpeningHandAction>
                .in_set(Rule("103.6")),
            comprehensive_rules::r103_8_first_turn::r103_8_first_turn().in_set(Rule("103.8")),
            comprehensive_rules::r117_3a_r117_3c_r117_3d_priority::r117_3a_r117_3c_r117_3d_priority
                .in_set(Rule("117.3a")),
        )
            .chain()
            .in_set(RuleSet::Turn),
    );
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
    use bevy::prelude::{App, Schedule, Update};

    use crate::Rule;

    use super::add_turn_systems;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        add_turn_systems(&mut app);

        assert_eq!(app.get_schedule(Update).map(Schedule::systems_len), Some(8));
        assert!(matches!(
            app.remove_systems_in_set(Update, Rule("103.6"), RemoveSystemsOnly),
            Ok(count) if count > 0
        ));
        assert!(matches!(
            app.remove_systems_in_set(Update, Rule("117.3a"), RemoveSystemsOnly),
            Ok(count) if count > 0
        ));
    }
}
