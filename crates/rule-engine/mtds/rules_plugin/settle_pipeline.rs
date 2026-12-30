use bevy::prelude::{App, ApplyDeferred, IntoScheduleConfigs};

use crate::Attempt;
use crate::Rule;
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
            ((
                comprehensive_rules::r702_145d_daybound::r702_145d_daybound.in_set(Rule("702.145d")),
                comprehensive_rules::r702_145g_nightbound::r702_145g_nightbound.in_set(Rule("702.145g")),
                comprehensive_rules::r702_145c_daybound::r702_145c_daybound.in_set(Rule("702.145c")),
                comprehensive_rules::r702_145f_nightbound::r702_145f_nightbound.in_set(Rule("702.145f")),
                comprehensive_rules::r702_131b_ascend::r702_131b_ascend.in_set(Rule("702.131b")),
                Attempt::<events::Destroy>::resolved_by(
                    comprehensive_rules::r701_8a_destroy::r701_8a_destroy,
                ) .in_set(Rule("701.8a")),
                Attempt::<events::RegenerationApplied>::resolved_by(
                    effects::RegenerationShield::applied,
                ),
                Attempt::<events::RemoveDamage>::resolved_by(
                    comprehensive_rules::r120_6_remove_damage::r120_6_remove_damage,
                ) .in_set(Rule("120.6")),
                Attempt::<events::MoveToZone>::resolved_by(
                    comprehensive_rules::r400_6_move_to_zone::r400_6_move_to_zone,
                ) .in_set(Rule("400.6")),
                comprehensive_rules::r729_3_merged_permanent_leaves::r729_3_merged_permanent_leaves .in_set(Rule("729.3")),
                comprehensive_rules::r122_6_put_counters::r122_6_put_counters().in_set(Rule("122.6")),
                Attempt::<events::BecomeDesignation>::resolved_by(
                    comprehensive_rules::r702_112b_becomes_designation::r702_112b_becomes_designation(),
                ) .in_set(Rule("702.112b")),
                comprehensive_rules::r701_52a_roll_to_visit::r701_52a_roll_to_visit().in_set(Rule("701.52a")),
            )
                .chain(), (
                Attempt::<events::LinkObjects>::resolved_by(
                    comprehensive_rules::r607_2a_linked_abilities::r607_2a_linked_abilities(),
                ) .in_set(Rule("607.2a")),
                Attempt::<events::Pair>::resolved_by(
                    comprehensive_rules::r702_95a_soulbond::r702_95a_soulbond(),
                ) .in_set(Rule("702.95a")),
                Attempt::<events::TurnFaceDown>::resolved_by(
                    comprehensive_rules::r708_2a_r708_2b_turn_face_down::r708_2a_r708_2b_turn_face_down,
                ) .in_set(Rule("708.2a")),
                Attempt::<events::Transform>::resolved_by(
                    comprehensive_rules::r701_27a_transform::r701_27a_transform,
                ) .in_set(Rule("701.27a")),
                Attempt::<events::Convert>::resolved_by(
                    comprehensive_rules::r701_28a_convert::r701_28a_convert,
                ) .in_set(Rule("701.28a")),
                comprehensive_rules::r708_8_turn_face_up::r708_8_turn_face_up().in_set(Rule("708.8")),
                comprehensive_rules::r702_179d_speed_increases::r702_179d_speed_increases() .in_set(Rule("702.179d")),
                comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                    events::DrawFromEmptyLibrary,
                >,
                comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                    events::LoseGame,
                >,
                comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::r614_1a_r614_5_r616_1_replacement_effects::<
                    events::WinGame,
                >,
                comprehensive_rules::r121_4_draw_from_empty_library::r121_4_draw_from_empty_library .in_set(Rule("121.4")),
                comprehensive_rules::r104_2a_wins_when_opponents_left::r104_2a_wins_when_opponents_left .in_set(Rule("104.2a")),
                (
                    comprehensive_rules::r104_3_lose_the_game::r104_3_lose_the_game.in_set(Rule("104.3")),
                    comprehensive_rules::r104_2_win_the_game::r104_2_win_the_game.in_set(Rule("104.2")),
                    comprehensive_rules::r104_4a_draw::r104_4a_draw.in_set(Rule("104.4a")),
                    comprehensive_rules::r104_5_leaves_the_game::r104_5_leaves_the_game.in_set(Rule("104.5")),
                    comprehensive_rules::r104_1_game_ends::r104_1_game_ends().in_set(Rule("104.1")),
                )
                    .chain(),
            )
                .chain(),
            )
                .chain(),
            ApplyDeferred,
            comprehensive_rules::r400_7a_continuous_effects_continue_on_permanent::r400_7a_continuous_effects_continue_on_permanent .in_set(Rule("400.7a")),
            zones::bevy_systems::freeze_last_known_after_state_based_actions::freeze_last_known_after_state_based_actions,
            comprehensive_rules::r702_151b_reconfigure_stops_being_a_creature::r702_151b_reconfigure_stops_being_a_creature() .in_set(Rule("702.151b")),
            comprehensive_rules::r611_3a_static_effects::r611_3a_static_effects.in_set(Rule("611.3a")),
            comprehensive_rules::r613_1_r613_4c_layers::r613_1_r613_4c_layers.in_set(Rule("613.1")),
            ApplyDeferred,
            comprehensive_rules::r400_7j_perform_follow_up_on_moved_object::r400_7j_perform_follow_up_on_moved_object .in_set(Rule("400.7j")),
            (
                comprehensive_rules::r603_2_r603_6a_triggered_abilities::r603_2_r603_6a_triggered_abilities .in_set(Rule("603.2")),
                comprehensive_rules::r603_6c_r700_4_leaves_the_battlefield::r603_6c_r700_4_leaves_the_battlefield .in_set(Rule("603.6c")),
                comprehensive_rules::r603_6_spell_put_into_graveyard::r603_6_spell_put_into_graveyard .in_set(Rule("603.6")),
                comprehensive_rules::r702_140d_mutate_triggers::r702_140d_mutate_triggers.in_set(Rule("702.140d")),
                comprehensive_rules::r119_9_life_gain_triggers::r119_9_life_gain_triggers.in_set(Rule("119.9")),
                comprehensive_rules::r121_1_draw_triggers::r121_1_draw_triggers.in_set(Rule("121.1")),
                comprehensive_rules::r701_17a_mill_triggers::r701_17a_mill_triggers.in_set(Rule("701.17a")),
                comprehensive_rules::r702_94a_miracle::r702_94a_miracle().in_set(Rule("702.94a")),
                comprehensive_rules::r702_62a_suspend::r702_62a_suspend().in_set(Rule("702.62a")),
                comprehensive_rules::r701_51a_r701_51b_r701_51c_open_attraction::r701_51a_r701_51b_r701_51c_open_attraction() .in_set(Rule("701.51a")),
            )
                .chain(),
            comprehensive_rules::r702_95e_paired_creature_becomes_unpaired::r702_95e_paired_creature_becomes_unpaired .in_set(Rule("702.95e")),
        )
            .chain()
            .in_set(RuleSet::SettlePipeline),
    );
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use bevy::prelude::{App, Entity, ResMut};

    use crate::EventsAnnounced;
    use crate::SettleEvents;
    use crate::cards;
    use crate::effects;
    use crate::rules::bevy_systems::settle_events::settle_events;
    use crate::testing;

    use super::settle_pipeline;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        settle_pipeline(&mut app);

        assert!(app.get_schedule(SettleEvents).is_some_and(|schedule| schedule.systems_len() > 0));
    }

    #[test]
    fn settles_in_one_pass_when_the_layer_output_is_unchanged() {
        let runs = Arc::new(AtomicUsize::new(0));
        let runs_in_system = runs.clone();
        let definition = (testing::GRIZZLY_BEARS.definition)();
        let entity = Entity::from_bits(1);
        let mut app = App::new();
        app.init_resource::<EventsAnnounced>();
        app.init_resource::<effects::LayerChanged>();
        app.add_systems(
            SettleEvents,
            move |mut layer_changed: ResMut<effects::LayerChanged>| {
                runs_in_system.fetch_add(1, Ordering::SeqCst);
                let characteristics = cards::Characteristics::from_printed(&definition, true);
                layer_changed.record(entity, &characteristics);
            },
        );
        let bears = (testing::GRIZZLY_BEARS.definition)();
        let characteristics = cards::Characteristics::from_printed(&bears, true);
        app.world_mut().resource_mut::<effects::LayerChanged>().record(entity, &characteristics);
        settle_events(app.world_mut());
        assert_eq!(runs.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn settles_again_only_while_the_layer_output_changes() {
        let runs = Arc::new(AtomicUsize::new(0));
        let runs_in_system = runs.clone();
        let definition = (testing::GRIZZLY_BEARS.definition)();
        let second = cards::Characteristics::from_printed(&definition, false);
        let entity = Entity::from_bits(1);
        let mut app = App::new();
        app.init_resource::<EventsAnnounced>();
        app.init_resource::<effects::LayerChanged>();
        app.add_systems(
            SettleEvents,
            move |mut layer_changed: ResMut<effects::LayerChanged>| {
                let run = runs_in_system.fetch_add(1, Ordering::SeqCst) + 1;
                let characteristics = match run {
                    1 => cards::Characteristics::from_printed(&definition, true),
                    _ => second.clone(),
                };
                layer_changed.record(entity, &characteristics);
            },
        );
        settle_events(app.world_mut());
        assert_eq!(runs.load(Ordering::SeqCst), 3);
    }
}
