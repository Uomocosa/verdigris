use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;

use crate::comprehensive_rules;
use crate::rules;
use magic_vocabulary::logic::event::Event;

pub fn resolved_by<E: Event, Marker>(
    default: impl IntoScheduleConfigs<ScheduleSystem, Marker>,
) -> ScheduleConfigs<ScheduleSystem> {
    (
        rules::bevy_systems::trace_attempt::trace_attempt::<E>,
        comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
            E,
        >,
        rules::bevy_systems::trace_resolve::trace_resolve::<E>,
        default,
    )
        .chain()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::{Chain, ScheduleConfigs};

    use bevy::ecs::schedule::IntoScheduleConfigs;
    use bevy::ecs::system::IntoSystem;

    use crate::Rule;
    use crate::events;
    use crate::plugins;

    use super::resolved_by;

    #[test]
    fn test_usage() {
        let configs = resolved_by::<events::Tap, _>(
            plugins::bevy_systems::event_rule::event_rule(
                magic_rules::comprehensive_rules::r701_26a_tap::r701_26a_tap,
            )
            .pipe(
                plugins::bevy_systems::carry_taps_untaps::carry_taps_untaps::<
                    events::Tap,
                    magic_vocabulary::logic::Outcome,
                    _,
                >(|tap: &events::Tap| tap.permanent, false),
            )
            .in_set(Rule("701.26a")),
        );
        let ScheduleConfigs::Configs {
            configs, metadata, ..
        } = configs
        else {
            panic!("resolved_by returns a group of systems");
        };
        assert_eq!(configs.len(), 4);
        assert!(matches!(metadata, Chain::Chained(_)));
    }
}
