use bevy::prelude::{App, ApplyDeferred, IntoScheduleConfigs};

use crate::Attempt;
use crate::RuleSet;
use crate::SettleEvents;
use crate::comprehensive_rules;
use crate::effects;
use crate::events;
use crate::zones;

pub fn settle_pipeline(app: &mut App) {
    app.add_systems(
        SettleEvents,
        (
            zones::bevy_systems::snapshot_last_known_in_settle_events::snapshot_last_known_in_settle_events,
            (
                comprehensive_rules::r702_131b_ascend::r702_131b_ascend,
                Attempt::<events::Destroy>::resolved_by(
                    comprehensive_rules::r701_8a_destroy::r701_8a_destroy,
                ),
                Attempt::<events::RegenerationApplied>::resolved_by(
                    effects::RegenerationShield::applied,
                ),
                Attempt::<events::RemoveDamage>::resolved_by(
                    comprehensive_rules::r120_6_remove_damage::r120_6_remove_damage,
                ),
                Attempt::<events::MoveToZone>::resolved_by(
                    comprehensive_rules::r400_6_move_to_zone::r400_6_move_to_zone,
                ),
                Attempt::<events::BecomeDesignation>::resolved_by(
                    comprehensive_rules::r702_112b_becomes_designation::r702_112b_becomes_designation(),
                ),
                Attempt::<events::LinkObjects>::resolved_by(
                    comprehensive_rules::r607_2a_linked_abilities::r607_2a_linked_abilities(),
                ),
                Attempt::<events::TurnFaceDown>::resolved_by(
                    comprehensive_rules::r708_2a_r708_2b_turn_face_down::r708_2a_r708_2b_turn_face_down,
                ),
                comprehensive_rules::r702_179d_speed_increases::r702_179d_speed_increases(),
                comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                    events::DrawFromEmptyLibrary,
                >,
                comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                    events::LoseGame,
                >,
                comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                    events::WinGame,
                >,
                comprehensive_rules::r121_4_draw_from_empty_library::r121_4_draw_from_empty_library,
                comprehensive_rules::r104_2a_wins_when_opponents_left::r104_2a_wins_when_opponents_left,
                (
                    comprehensive_rules::r104_3_lose_the_game::r104_3_lose_the_game,
                    comprehensive_rules::r104_2_win_the_game::r104_2_win_the_game,
                    comprehensive_rules::r104_4a_draw::r104_4a_draw,
                    comprehensive_rules::r104_5_leaves_the_game::r104_5_leaves_the_game,
                    comprehensive_rules::r104_1_game_ends::r104_1_game_ends,
                )
                    .chain(),
            )
                .chain(),
            ApplyDeferred,
            zones::bevy_systems::freeze_last_known_after_state_based_actions::freeze_last_known_after_state_based_actions,
            comprehensive_rules::r702_151b_reconfigure_stops_being_a_creature::r702_151b_reconfigure_stops_being_a_creature(),
            comprehensive_rules::r611_3a_static_effects::r611_3a_static_effects,
            comprehensive_rules::r613_1_r613_4c_layers::r613_1_r613_4c_layers,
            ApplyDeferred,
            comprehensive_rules::r400_7j_perform_follow_up_on_moved_object::r400_7j_perform_follow_up_on_moved_object,
            (
                comprehensive_rules::r603_2_r603_6a_triggered_abilities::r603_2_r603_6a_triggered_abilities,
                comprehensive_rules::r603_6c_r700_4_leaves_the_battlefield::r603_6c_r700_4_leaves_the_battlefield,
                comprehensive_rules::r119_9_life_gain_triggers::r119_9_life_gain_triggers,
                comprehensive_rules::r702_35a_madness::r702_35a_madness(),
            )
                .chain(),
        )
            .chain()
            .in_set(RuleSet::SettlePipeline),
    );
}

#[cfg(test)]
mod tests {
    use bevy::prelude::App;

    use crate::SettleEvents;

    use super::settle_pipeline;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        settle_pipeline(&mut app);

        assert!(app.get_schedule(SettleEvents).is_some_and(|schedule| schedule.systems_len() > 0));
    }
}
