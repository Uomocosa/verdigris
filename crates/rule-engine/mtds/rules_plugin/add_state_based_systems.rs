use bevy::ecs::system::IntoSystem;
use bevy::prelude::{App, In, IntoScheduleConfigs, Update};

use crate::Rule;
use crate::RuleSet;
use crate::StateBasedActions;
use crate::TriggerStack;
use crate::comprehensive_rules;
use crate::rules;
use crate::sdk;

pub fn add_state_based_systems(app: &mut App) {
    app.configure_sets(
        StateBasedActions,
        (
            Rule("704.5f"),
            Rule("122.3"),
            Rule("704.5j"),
            Rule("704.5k"),
            Rule("704.5a"),
        )
            .chain(),
    );
    app.add_systems(
        StateBasedActions,
        (
            sdk::bevy_systems::ingest_answered::ingest_answered,
            comprehensive_rules::r704_5f_zero_toughness::r704_5f_zero_toughness
                .pipe(move |In(outcome): In<magic_vocabulary::logic::Outcome>, mut actor: sdk::Actor| {
                    actor.carry_outcome((outcome, Vec::new()), rules::EventId("704.5f/zero-toughness"));
                })
                .in_set(Rule("704.5f")),
            comprehensive_rules::r704_5g_lethal_damage::r704_5g_lethal_damage,
            comprehensive_rules::r704_5h_deathtouch_damage::r704_5h_deathtouch_damage,
            comprehensive_rules::r704_5q_counter_cancellation::r704_5q_counter_cancellation,
            comprehensive_rules::r122_3_remove_counters::r122_3_remove_counters()
                .in_set(Rule("122.3")),
            comprehensive_rules::r704_5j_legend_rule::r704_5j_legend_rule
                .pipe(move |In(outcome): In<Result<magic_vocabulary::logic::Outcome, sdk::Waiting>>, mut actor: sdk::Actor| {
                    actor.carry_outcome(
                        sdk::traits::into_outcome::IntoOutcome::into_outcome(outcome),
                        rules::EventId("704.5j/legend-rule"),
                    );
                })
                .in_set(Rule("704.5j")),
            comprehensive_rules::r704_5k_world_rule::r704_5k_world_rule.in_set(Rule("704.5k")),
            comprehensive_rules::r704_5m_aura_illegal::r704_5m_aura_illegal,
            comprehensive_rules::r704_5n_equipment_illegal::r704_5n_equipment_illegal,
            comprehensive_rules::r704_5d_token_outside_battlefield::r704_5d_token_outside_battlefield,
            comprehensive_rules::r704_5e_copy_outside_stack::r704_5e_copy_outside_stack,
            comprehensive_rules::r704_5a_zero_life::r704_5a_zero_life
                .pipe(sdk::bevy_systems::carry_state_based::carry_state_based::<magic_vocabulary::logic::Outcome>)
                .in_set(Rule("704.5a")),
            comprehensive_rules::r704_5b_empty_library::r704_5b_empty_library,
            comprehensive_rules::r704_5c_poison::r704_5c_poison,
            comprehensive_rules::r704_3_state_based_abilities::r704_3_state_based_abilities,
            comprehensive_rules::r714_4_sacrifice_saga::r714_4_sacrifice_saga,
            comprehensive_rules::r903_10a_commander_damage::r903_10a_commander_damage(),
            comprehensive_rules::r903_9a_commander_returns_to_command_zone::r903_9a_commander_returns_to_command_zone(),
            comprehensive_rules::r704_5u_sector_designations::r704_5u_sector_designations(),
        )
            .chain(),
    );
    app.add_systems(
        TriggerStack,
        comprehensive_rules::r603_3d_trigger_targets::r603_3d_trigger_targets(),
    );
    app.add_systems(
        Update,
        (
            comprehensive_rules::r603_4_intervening_if::r603_4_intervening_if,
            comprehensive_rules::r603_7_delayed_triggered_abilities::r603_7_delayed_triggered_abilities,
            comprehensive_rules::r603_3b_apnap_trigger_order::r603_3b_apnap_trigger_order,
            comprehensive_rules::r603_3_triggers_on_stack::r603_3_triggers_on_stack,
            comprehensive_rules::r117_5_r704_3_state_based_actions::r117_5_r704_3_state_based_actions,
            comprehensive_rules::r800_4a_priority_of_a_player_who_left::r800_4a_priority_of_a_player_who_left(),
        )
            .chain()
            .in_set(RuleSet::StateBased),
    );
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{App, Schedule, Update};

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
            Some(27)
        );
        assert_eq!(
            app.get_schedule(TriggerStack).map(Schedule::systems_len),
            Some(2)
        );
    }
}
