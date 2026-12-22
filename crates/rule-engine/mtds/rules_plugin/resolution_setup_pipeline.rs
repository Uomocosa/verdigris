use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;

use crate::comprehensive_rules;
use crate::events;
use crate::rules;

pub fn resolution_setup_pipeline() -> ScheduleConfigs<ScheduleSystem> {
    (
        (
            (
                comprehensive_rules::r117_4_priority::r117_4_priority,
                comprehensive_rules::r608_2a_intervening_if::r608_2a_intervening_if,
                comprehensive_rules::r608_2b_illegal_targets::r608_2b_illegal_targets,
            )
                .chain(),
            rules::bevy_systems::settle_events::settle_events,
            comprehensive_rules::r702_131a_ascend::r702_131a_ascend,
            comprehensive_rules::r702_50a_epic::r702_50a_epic,
            rules::bevy_systems::settle_events::settle_events,
            (
                comprehensive_rules::r608_2_r608_2c_resolve::r608_2_r608_2c_resolve(),
                comprehensive_rules::r701_10a_r701_10b_double_power::r701_10a_r701_10b_double_power,
                comprehensive_rules::r511_2_at_end_of_combat_triggers::r511_2_at_end_of_combat_triggers,
                comprehensive_rules::r119_5_set_life_total::r119_5_set_life_total,
                comprehensive_rules::r611_2a_continuous_effects::r611_2a_continuous_effects(),
            )
                .chain(),
        )
            .chain(),
        (
            (
                comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                    events::Draw,
                >,
                comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                    events::Mill,
                >,
                comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                    events::Create,
                >,
                comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                    events::Counter,
                >,
                comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                    events::DealDamage,
                >,
                comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                    events::ModifyPowerToughness,
                >,
                comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                    events::GainControl,
                >,
                comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                    events::GainKeyword,
                >,
                comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                    events::ApplyModification,
                >,
                comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                    events::BecomeColor,
                >,
                comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                    events::SetLifeTotal,
                >,
            )
                .chain(),
            (
                (
                    comprehensive_rules::r120_3_damage_results::r120_3_damage_results,
                    comprehensive_rules::r120_3a_damage_to_a_player::r120_3a_damage_to_a_player,
                    comprehensive_rules::r120_3e_damage_to_a_creature::r120_3e_damage_to_a_creature,
                )
                    .chain(),
                rules::bevy_systems::resolution_hooks::resolution_hooks::<events::DealDamage>,
                (
                    comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                        events::LoseLife,
                    >,
                    comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                        events::GainLife,
                    >,
                )
                    .chain(),
            )
                .chain(),
        )
            .chain(),
    )
        .chain()
}

#[cfg(test)]
mod tests {
    use super::resolution_setup_pipeline;

    #[test]
    fn test_usage() {
        let pipeline = resolution_setup_pipeline();
        assert!(matches!(
            pipeline,
            bevy::ecs::schedule::ScheduleConfigs::Configs { .. }
        ));
    }
}
