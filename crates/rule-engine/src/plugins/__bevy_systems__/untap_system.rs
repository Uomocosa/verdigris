use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::{IntoSystem, ScheduleSystem};
use magic_vocabulary::logic::Outcome;

use crate::Rule;
use crate::comprehensive_rules;
use crate::events;
use crate::plugins::bevy_systems::carry_taps_untaps::carry_taps_untaps;
use crate::plugins::bevy_systems::event_rule::event_rule;
use crate::rules;

pub fn untap_system() -> ScheduleConfigs<ScheduleSystem> {
    (
        rules::bevy_systems::trace_attempt::trace_attempt::<events::Untap>,
        comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::
            r614_1a_r614_5_r616_1_replacement_effects::<events::Untap>,
        rules::bevy_systems::trace_resolve::trace_resolve::<events::Untap>,
        event_rule(magic_rules::comprehensive_rules::r701_26b_untap::r701_26b_untap)
            .pipe(carry_taps_untaps::<events::Untap, Outcome, _>(
                |untap: &events::Untap| untap.permanent,
                true,
            ))
            .in_set(Rule("701.26b")),
    )
        .chain()
}
