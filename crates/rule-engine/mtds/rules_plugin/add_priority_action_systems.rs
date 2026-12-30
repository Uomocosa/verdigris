use crate::events;
use bevy::prelude::{App, IntoScheduleConfigs, Update};

use crate::Attempt;
use crate::Rule;
use crate::RuleSet;
use crate::comprehensive_rules;

pub fn add_priority_action_systems(app: &mut App) {
    app.add_systems(
        Update,
        (
            (
                comprehensive_rules::r601_2a_cast::r601_2a_cast.in_set(Rule("601.2a")),
                comprehensive_rules::r601_2c_targets::r601_2c_targets().in_set(Rule("601.2c")),
                comprehensive_rules::r601_2e_legality::r601_2e_legality.in_set(Rule("601.2e")),
                comprehensive_rules::r611_3a_static_effects::r611_3a_static_effects.in_set(Rule("611.3a")),
                comprehensive_rules::r601_2f_total_cost::r601_2f_total_cost.in_set(Rule("601.2f")),
                comprehensive_rules::r119_4_r119_8_pay_life::r119_4_r119_8_pay_life().in_set(Rule("119.4")),
                comprehensive_rules::r601_2h_pay::r601_2h_pay().in_set(Rule("601.2h")),
            )
                .chain(),
            comprehensive_rules::r508_1a_declare_attackers::r508_1a_declare_attackers().in_set(Rule("508.1a")),
            Attempt::<events::Attack>::resolved_by(
                (
                    comprehensive_rules::r508_1f_tap_attackers::r508_1f_tap_attackers.in_set(Rule("508.1f")),
                    comprehensive_rules::r508_1g_r508_1h_r508_1i_r508_1j_attack_costs::r508_1g_r508_1h_r508_1i_r508_1j_attack_costs().in_set(Rule("508.1g")),
                    comprehensive_rules::r508_1k_becomes_attacking::r508_1k_becomes_attacking.in_set(Rule("508.1k")),
                )
                    .chain(),
            ),
            comprehensive_rules::r506_5_r508_1m_r508_2a_r508_3a_attack_triggers::r506_5_r508_1m_r508_2a_r508_3a_attack_triggers.in_set(Rule("506.5")),
            comprehensive_rules::r611_3a_static_effects::r611_3a_static_effects.in_set(Rule("611.3a")),
            (
                comprehensive_rules::r509_1a_declare_blockers::r509_1a_declare_blockers.in_set(Rule("509.1a")),
                Attempt::<events::DeclareBlocker>::resolved_by(
                    comprehensive_rules::r509_1g_becomes_blocking::r509_1g_becomes_blocking,
                )
                .in_set(Rule("509.1g")),
                comprehensive_rules::r509_1h_becomes_blocked::r509_1h_becomes_blocked.in_set(Rule("509.1h")),
            )
                .chain(),
            comprehensive_rules::r702_22h_r702_22i_banding::r702_22h_r702_22i_banding().in_set(Rule("702.22h")),
            (
                comprehensive_rules::r509_1i_r509_2a_r509_3a_r509_3c_blocker_triggers::r509_1i_r509_2a_r509_3a_r509_3c_blocker_triggers.in_set(Rule("509.1i")),
                comprehensive_rules::r509_3b_r509_3f_blocks_a_creature::r509_3b_r509_3f_blocks_a_creature.in_set(Rule("509.3b")),
                comprehensive_rules::r509_3g_attacks_and_isnt_blocked::r509_3g_attacks_and_isnt_blocked.in_set(Rule("509.3g")),
            )
                .chain(),
            (
                comprehensive_rules::r116_2b_turn_face_up::r116_2b_turn_face_up.in_set(Rule("116.2b")),
                comprehensive_rules::r116_2k_plot_special_action::r116_2k_plot_special_action.in_set(Rule("116.2k")),
                comprehensive_rules::r116_2g_companion_special_action::r116_2g_companion_special_action.in_set(Rule("116.2g")),
                comprehensive_rules::r116_2h_foretell_special_action::r116_2h_foretell_special_action.in_set(Rule("116.2h")),
                comprehensive_rules::r116_2f_suspend_special_action::r116_2f_suspend_special_action.in_set(Rule("116.2f")),
                comprehensive_rules::r116_2j_turn_conspiracy_face_up::r116_2j_turn_conspiracy_face_up.in_set(Rule("116.2j")),
            )
                .chain(),
            comprehensive_rules::r305_1_r305_2_r305_3_play_land::r305_1_r305_2_r305_3_play_land.in_set(Rule("305.1")),
            comprehensive_rules::r305_6_basic_land_mana_ability::r305_6_basic_land_mana_ability.in_set(Rule("305.6")),
            (
                comprehensive_rules::r602_2_activate_ability::r602_2_activate_ability().in_set(Rule("602.2")),
                comprehensive_rules::r605_3a_mana_abilities::r605_3a_mana_abilities.in_set(Rule("605.3a")),
            )
                .chain(),
            (
                comprehensive_rules::r601_2g_mana_abilities::r601_2g_mana_abilities.in_set(Rule("601.2g")),
                comprehensive_rules::r601_2i_cast_triggers::r601_2i_cast_triggers.in_set(Rule("601.2i")),
                comprehensive_rules::r903_8_commander_tax::r903_8_commander_tax.in_set(Rule("903.8")),
            )
                .chain(),
            comprehensive_rules::r104_3a_concede::r104_3a_concede.in_set(Rule("104.3a")),
            comprehensive_rules::r104_3_lose_the_game::r104_3_lose_the_game.in_set(Rule("104.3")),
            comprehensive_rules::r104_5_leaves_the_game::r104_5_leaves_the_game.in_set(Rule("104.5")),
            comprehensive_rules::r800_4a_priority_of_a_player_who_left::r800_4a_priority_of_a_player_who_left().in_set(Rule("800.4a")),
        )
            .chain()
            .in_set(RuleSet::PriorityAction),
    );
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
    use bevy::prelude::{App, Schedule, Update};

    use crate::Rule;

    use super::add_priority_action_systems;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        add_priority_action_systems(&mut app);

        assert_eq!(
            app.get_schedule(Update).map(Schedule::systems_len),
            Some(72),
            "+3 attack-cost ask/pay/locked-mana (508.1g–j) in the Attack resolved_by chain between r508_1f and r508_1k; -2 enlist ask/pay removed from the r508_1a chain (508.1g, now collected by the 508.1g–j step); 508.1f tap moved into the Attack resolved_by chain before 508.1k (was Added<Attacking> after the attack triggers); 701.26a tap resolver moved to the resolution actions set; 44 + take_the_chosen_delve_cards (702.66a) in the 601.2h chain; +2 assist take in the 601.2h chain (702.132a); take_the_additional_cost_answer announcing additional costs (601.2b) in the 601.2c chain; r601_2e_legality checks and asks for cast-cost cards (601.2e); take_the_chosen_cost_cards moves from the 601.2c chain into the 601.2h chain; + announce_bands in the r508_1a chain (508.1e); + take_the_chosen_tap_others (602.2) in the r602_2 chain; + take_the_chosen_return_to_hand (702.49a) in the r602_2 chain; + take_the_chosen_materials (702.167a) in the r602_2 chain; + r116_2b_turn_face_up (116.2b); + take_the_mode_answer (700.2a) in the 601.2c chain; + r116_2k_plot_special_action (116.2k); + r116_2h_foretell_special_action (116.2h); + r116_2f_suspend_special_action (116.2f); + propagate/announce band blocks in the r702_22h_r702_22i_banding chain after the 509.1g/1h chain (702.22h); + take_the_variable_answer (601.2b) in the 601.2c chain; + take_the_splice_answer (702.47a) in the 601.2c chain; +2 phyrexian announcement/pay split in the r119 chain (601.2b/702.150a); + r116_2g_companion_special_action (116.2g); + r116_2j_turn_conspiracy_face_up (116.2j); + r903_8_commander_tax (903.8); + r611_3a_static_effects before r601_2f_total_cost (611.3a: a grant to a spell on the stack exists before the total is locked); +2 attack-cost settle steps in the r508_1g–j chain (508.1j: settle_discard_attack_costs counts a discard cost down on Did<Discard>; 508.2: give_fresh_priority_when_declaration_settles restarts the passes that backed out a locked cost); +1 reveal_face_down_conspiracies_of_players_who_left in the r800_4a chain (800.4a: a leaving player's conspiracies are revealed first); +2 hybrid colour announcement systems (601.2b) in the r601_2h chain; +2 requests_held_for_players_who_left_are_released and offers_held_for_players_who_left_are_dropped in the r800_4a chain (800.4a: a held request of a player who left counts as answered, declined or not paid, so the game goes on)"
        );
        for rule in ["601.2a", "508.1g", "509.1g"] {
            assert!(matches!(
                app.remove_systems_in_set(Update, Rule(rule), RemoveSystemsOnly),
                Ok(count) if count > 0
            ));
        }
        assert!(
            matches!(
                app.remove_systems_in_set(Update, Rule("611.3a"), RemoveSystemsOnly),
                Ok(2)
            ),
            "611.3a runs twice in this pipeline: before 601.2f and after the attack triggers"
        );
    }
}
