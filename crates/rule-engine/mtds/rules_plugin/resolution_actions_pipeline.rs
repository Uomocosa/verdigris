use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;

use crate::Attempt;
use crate::comprehensive_rules;
use crate::events;

pub fn resolution_actions_pipeline() -> ScheduleConfigs<ScheduleSystem> {
    (
        (
            Attempt::<events::AddPhase>::resolved_by(
                comprehensive_rules::r500_8_add_phases::r500_8_add_phases,
            ),
            Attempt::<events::AddTurn>::resolved_by(
                comprehensive_rules::r500_7_extra_turns::r500_7_extra_turns,
            ),
            Attempt::<events::Attach>::resolved_by(
                comprehensive_rules::r701_3_attach::r701_3_attach,
            ),
            comprehensive_rules::r121_1_r121_2_draw::r121_1_r121_2_draw,
            comprehensive_rules::r701_17a_mill::r701_17a_mill,
            comprehensive_rules::r119_3_life_loss::r119_3_life_loss,
        )
            .chain(),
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
        Attempt::<events::PutIntoZone>::resolved_by(
            comprehensive_rules::r400_3_put_into_zone::r400_3_put_into_zone,
        ),
        Attempt::<events::EnterTheBattlefield>::resolved_by(
            comprehensive_rules::r110_1_enter_the_battlefield::r110_1_enter_the_battlefield,
        ),
        (
            comprehensive_rules::r702_112b_becomes_designation::r702_112b_becomes_designation(),
            comprehensive_rules::r122_6a_enters_with_counters::r122_6a_enters_with_counters,
            comprehensive_rules::r400_7j_perform_follow_up_on_moved_object::r400_7j_perform_follow_up_on_moved_object,
        )
            .chain(),
        Attempt::<events::PutCounters>::resolved_by(
            comprehensive_rules::r122_6_put_counters::r122_6_put_counters,
        ),
        comprehensive_rules::r110_5b_enters_untapped::r110_5b_enters_untapped,
        (comprehensive_rules::r608_3e_cannot_enter::r608_3e_cannot_enter,).chain(),
    )
        .chain()
}

#[cfg(test)]
mod tests {
    use super::resolution_actions_pipeline;

    #[test]
    fn test_usage() {
        let pipeline = resolution_actions_pipeline();
        assert!(matches!(
            pipeline,
            bevy::ecs::schedule::ScheduleConfigs::Configs { .. }
        ));
    }
}
