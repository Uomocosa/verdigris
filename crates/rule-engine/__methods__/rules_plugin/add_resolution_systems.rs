use crate::events;
use bevy::prelude::{App, IntoScheduleConfigs, Update};

use crate::Attempt;
use crate::RuleSet;
use crate::comprehensive_rules;
use crate::rules;

pub fn add_resolution_systems(app: &mut App) {
    app.add_systems(
        Update,
        (
            (
                comprehensive_rules::r117_4_priority::r117_4_priority,
                comprehensive_rules::r608_2a_intervening_if::r608_2a_intervening_if,
                comprehensive_rules::r608_2b_illegal_targets::r608_2b_illegal_targets,
                comprehensive_rules::r608_2_r608_2c_resolve::r608_2_r608_2c_resolve(),
                comprehensive_rules::r701_10a_r701_10b_double_power::r701_10a_r701_10b_double_power,
                comprehensive_rules::r511_2_at_end_of_combat_triggers::r511_2_at_end_of_combat_triggers,
                comprehensive_rules::r119_5_set_life_total::r119_5_set_life_total,
                comprehensive_rules::r611_2a_continuous_effects::r611_2a_continuous_effects,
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
            (
                Attempt::<events::AddPhase>::resolved_by(
                    comprehensive_rules::r500_8_add_phases::r500_8_add_phases,
                ),
                Attempt::<events::AddTurn>::resolved_by(
                    comprehensive_rules::r500_7_extra_turns::r500_7_extra_turns,
                ),
                comprehensive_rules::r121_1_r121_2_draw::r121_1_r121_2_draw,
                comprehensive_rules::r701_17a_mill::r701_17a_mill,
                comprehensive_rules::r119_3_life_loss::r119_3_life_loss,
                (
                    comprehensive_rules::r701_9b_choose_discards::r701_9b_choose_discards(),
                    Attempt::<events::Discard>::resolved_by(
                        comprehensive_rules::r701_9a_discard::r701_9a_discard,
                    ),
                )
                    .chain(),
                comprehensive_rules::r701_21a_sacrifice::r701_21a_sacrifice(),
                Attempt::<events::Regenerate>::resolved_by(
                    comprehensive_rules::r701_19a_regenerate::r701_19a_regenerate,
                ),
                comprehensive_rules::r701_6a_counter::r701_6a_counter,
                comprehensive_rules::r510_3a_combat_damage_triggers::r510_3a_combat_damage_triggers,
                comprehensive_rules::r608_2n_graveyard::r608_2n_graveyard,
                comprehensive_rules::r608_3a_permanent_enters::r608_3a_permanent_enters,
                comprehensive_rules::r701_7a_create_tokens::r701_7a_create_tokens,
                Attempt::<events::BeginTheGameOnTheBattlefield>::resolved_by(
                    comprehensive_rules::r103_6a_begin_the_game_on_the_battlefield::r103_6a_begin_the_game_on_the_battlefield,
                ),
                Attempt::<events::EnterTheBattlefield>::resolved_by(
                    comprehensive_rules::r110_1_enter_the_battlefield::r110_1_enter_the_battlefield,
                ),
                comprehensive_rules::r122_6a_enters_with_counters::r122_6a_enters_with_counters,
                Attempt::<events::PutCounters>::resolved_by(
                    comprehensive_rules::r122_6_put_counters::r122_6_put_counters,
                ),
                comprehensive_rules::r110_5b_enters_untapped::r110_5b_enters_untapped,
                (comprehensive_rules::r608_3e_cannot_enter::r608_3e_cannot_enter,).chain(),
            )
                .chain(),
        )
            .chain()
            .in_set(RuleSet::Resolution),
    );
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{App, Schedule, Update};

    use super::add_resolution_systems;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        add_resolution_systems(&mut app);

        assert_eq!(
            app.get_schedule(Update).map(Schedule::systems_len),
            Some(52)
        );
    }
}
