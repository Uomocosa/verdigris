use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;

use crate::Rule;
use crate::comprehensive_rules;
use crate::events;
use crate::plugins;
use crate::rules;

pub fn resolution_setup_pipeline() -> ScheduleConfigs<ScheduleSystem> {
    (
        (
            (
                comprehensive_rules::r117_4_priority::r117_4_priority.in_set(Rule("117.4")),
                comprehensive_rules::r608_2a_intervening_if::r608_2a_intervening_if.in_set(Rule("608.2a")),
                comprehensive_rules::r608_2b_illegal_targets::r608_2b_illegal_targets.in_set(Rule("608.2b")),
            )
                .chain(),
            rules::bevy_systems::settle_events::settle_events,
            (
                comprehensive_rules::r608_2_r608_2c_resolve::r608_2_r608_2c_resolve().in_set(Rule("608.2c")),
                comprehensive_rules::r701_10a_r701_10b_double_power::r701_10a_r701_10b_double_power .in_set(Rule("701.10a")),
                comprehensive_rules::r511_2_at_end_of_combat_triggers::r511_2_at_end_of_combat_triggers .in_set(Rule("511.2")),
                comprehensive_rules::r119_5_set_life_total::r119_5_set_life_total.in_set(Rule("119.5")),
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
            comprehensive_rules::r611_2a_continuous_effects::r611_2a_continuous_effects() .in_set(Rule("611.2a")),
            (
                (
                    comprehensive_rules::r120_3_damage_results::r120_3_damage_results.in_set(Rule("120.3")),
                    comprehensive_rules::r120_3a_damage_to_a_player::r120_3a_damage_to_a_player .in_set(Rule("120.3a")),
                    plugins::bevy_systems::game_and_events_rule::game_and_events_rule::<events::DealDamage, _, _>(
                        |game: &magic_engine::Game, events: &verdigris_plugin::Events| -> magic_vocabulary::logic::Outcome {
                            let rule = magic_rules::comprehensive_rules::r120_3c_damage_to_a_planeswalker::r120_3c_damage_to_a_planeswalker;
                            events.resolve::<events::DealDamage>().into_iter().map(|damage| rule(game, damage)).collect()
                        },
                        "120.3c/damage-to-a-planeswalker",
                        "120.3c",
                    ) .in_set(Rule("120.3c")),
                    comprehensive_rules::r120_3e_damage_to_a_creature::r120_3e_damage_to_a_creature .in_set(Rule("120.3e")),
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
