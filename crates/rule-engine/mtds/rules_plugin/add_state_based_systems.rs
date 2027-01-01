use bevy::prelude::{App, IntoScheduleConfigs, Update};

use crate::Rule;
use crate::RuleSet;
use crate::StateBasedActions;
use crate::TriggerStack;
use crate::comprehensive_rules;
use crate::plugins;

pub fn add_state_based_systems(app: &mut App) {
    app.configure_sets(
        StateBasedActions,
        (
            Rule("704.5f"),
            Rule("122.3"),
            Rule("704.5i"),
            Rule("704.5j"),
            Rule("704.5k"),
            Rule("704.5a"),
        )
            .chain(),
    );
    app.add_systems(
        StateBasedActions,
        (
            (
                plugins::bevy_systems::ingest_answered::ingest_answered,
                plugins::bevy_systems::borrowed_game_rule::borrowed_game_rule(
                    magic_rules::comprehensive_rules::r704_5f_zero_toughness::r704_5f_zero_toughness,
                    "704.5f/zero-toughness",
                    "704.5f",
                )
                    .in_set(Rule("704.5f")),
                comprehensive_rules::r704_5g_lethal_damage::r704_5g_lethal_damage.in_set(Rule("704.5g")),
                comprehensive_rules::r704_5h_deathtouch_damage::r704_5h_deathtouch_damage.in_set(Rule("704.5h")),
                comprehensive_rules::r704_5q_counter_cancellation::r704_5q_counter_cancellation.in_set(Rule("704.5q")),
                comprehensive_rules::r122_3_remove_counters::r122_3_remove_counters()
                    .in_set(Rule("122.3")),
                plugins::bevy_systems::game_rule::game_rule(
                    magic_rules::comprehensive_rules::r704_5i_zero_loyalty::r704_5i_zero_loyalty,
                    "704.5i/zero-loyalty",
                    "704.5i",
                )
                    .in_set(Rule("704.5i")),
            )
            .chain(),
            (
                plugins::bevy_systems::game_rule::game_rule(
                    magic_rules::comprehensive_rules::r704_5j_legend_rule::r704_5j_legend_rule,
                    "704.5j/legend-rule",
                    "704.5j",
                )
                    .in_set(Rule("704.5j")),
                plugins::bevy_systems::game_rule::game_rule(
                    magic_rules::comprehensive_rules::r704_5k_world_rule::r704_5k_world_rule,
                    "704.5k/world-rule",
                    "704.5k",
                )
                    .in_set(Rule("704.5k")),
                comprehensive_rules::r704_5m_aura_illegal::r704_5m_aura_illegal.in_set(Rule("704.5m")),
                comprehensive_rules::r704_5n_equipment_illegal::r704_5n_equipment_illegal.in_set(Rule("704.5n")),
                comprehensive_rules::r704_5d_token_outside_battlefield::r704_5d_token_outside_battlefield.in_set(Rule("704.5d")),
                comprehensive_rules::r704_5e_copy_outside_stack::r704_5e_copy_outside_stack.in_set(Rule("704.5e")),
                plugins::bevy_systems::borrowed_game_rule::borrowed_game_rule(
                    magic_rules::comprehensive_rules::r704_5a_zero_life::r704_5a_zero_life,
                    "704.5a/zero-life",
                    "704.5a",
                )
                    .in_set(Rule("704.5a")),
                comprehensive_rules::r704_5b_empty_library::r704_5b_empty_library.in_set(Rule("704.5b")),
                plugins::bevy_systems::game_rule::game_rule(
                    magic_rules::comprehensive_rules::r704_5c_poison::r704_5c_poison,
                    "704.5c/poison",
                    "704.5c",
                )
                    .in_set(Rule("704.5c")),
                comprehensive_rules::r704_3_state_based_abilities::r704_3_state_based_abilities.in_set(Rule("704.3")),
                comprehensive_rules::r714_4_sacrifice_saga::r714_4_sacrifice_saga.in_set(Rule("714.4")),
                comprehensive_rules::r903_10a_commander_damage::r903_10a_commander_damage().in_set(Rule("903.10a")),
                comprehensive_rules::r903_9a_commander_returns_to_command_zone::r903_9a_commander_returns_to_command_zone().in_set(Rule("903.9a")),
                comprehensive_rules::r704_5u_sector_designations::r704_5u_sector_designations().in_set(Rule("704.5u")),
            )
            .chain(),
        )
            .chain(),
    );
    app.add_systems(
        TriggerStack,
        comprehensive_rules::r603_3d_trigger_targets::r603_3d_trigger_targets()
            .in_set(Rule("603.3d")),
    );
    app.add_systems(
        Update,
        (
            comprehensive_rules::r603_4_intervening_if::r603_4_intervening_if.in_set(Rule("603.4")),
            comprehensive_rules::r603_7_delayed_triggered_abilities::r603_7_delayed_triggered_abilities.in_set(Rule("603.7")),
            comprehensive_rules::r603_3b_apnap_trigger_order::r603_3b_apnap_trigger_order.in_set(Rule("603.3b")),
            comprehensive_rules::r603_3_triggers_on_stack::r603_3_triggers_on_stack.in_set(Rule("603.3")),
            comprehensive_rules::r117_5_r704_3_state_based_actions::r117_5_r704_3_state_based_actions.in_set(Rule("117.5")),
            comprehensive_rules::r800_4a_priority_of_a_player_who_left::r800_4a_priority_of_a_player_who_left().in_set(Rule("800.4a")),
        )
            .chain()
            .in_set(RuleSet::StateBased),
    );
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
    use bevy::prelude::{App, Schedule, Update};

    use crate::Rule;
    use crate::StateBasedActions;
    use crate::TriggerStack;

    use super::add_state_based_systems;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        add_state_based_systems(&mut app);

        assert_eq!(
            app.get_schedule(Update).map(Schedule::systems_len),
            Some(11),
            "8 + r104_1_game_ends is a chain of two (mark_the_game_ended, reveal_face_down_conspiracies); +2 requests_held_for_players_who_left_are_released and offers_held_for_players_who_left_are_dropped in the r800_4a chain (800.4a: a held request of a player who left counts as answered, declined or not paid, so the game goes on)"
        );
        assert_eq!(
            app.get_schedule(StateBasedActions).map(Schedule::systems_len),
            Some(28)
        );
        assert_eq!(
            app.get_schedule(TriggerStack).map(Schedule::systems_len),
            Some(2)
        );
        assert!(matches!(
            app.remove_systems_in_set(StateBasedActions, Rule("704.5g"), RemoveSystemsOnly),
            Ok(count) if count > 0
        ));
        assert!(matches!(
            app.remove_systems_in_set(Update, Rule("603.4"), RemoveSystemsOnly),
            Ok(count) if count > 0
        ));
        assert!(matches!(
            app.remove_systems_in_set(TriggerStack, Rule("603.3d"), RemoveSystemsOnly),
            Ok(count) if count > 0
        ));
    }

    #[test]
    fn a_rule_that_reads_the_game_runs_once_per_check() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};

        use bevy::ecs::system::RunSystemOnce;
        use magic_vocabulary::logic::Outcome;
        use magic_vocabulary::prelude::{GRAVEYARD, OWNER, creature};

        use crate::plugins::bevy_systems::borrowed_game_rule::borrowed_game_rule;
        use crate::testing::*;

        let (mut game, _players) =
            MockGame::new([P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]), P2]);
        let runs = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&runs);
        let system = borrowed_game_rule(
            move |game: &magic_engine::Game| -> Outcome {
                counted.fetch_add(1, Ordering::Relaxed);
                game.each(creature())
                    .with(|creature| creature.toughness() <= 0)
                    .put_into(GRAVEYARD.of(OWNER))
            },
            "704.5f/zero-toughness",
            "704.5f",
        );
        game.app.world_mut().run_system_once(system).unwrap();
        assert_eq!(
            runs.load(Ordering::Relaxed),
            1,
            "one check runs the rule once"
        );
    }
}
