use crate::events;
use bevy::ecs::schedule::SystemCondition;
use bevy::prelude::{App, IntoScheduleConfigs, Update, on_message};

use crate::Attempt;
use crate::Did;
use crate::Rule;
use crate::RuleSet;
use crate::comprehensive_rules;
use crate::history;
use crate::plugins;
use crate::rules;
use magic_rules::comprehensive_rules::r507_1_choose_defending_player::r507_1_choose_defending_player;
use magic_vocabulary::logic::Step;

pub fn add_step_started_systems(app: &mut App) {
    app.add_systems(
        Update,
        (
            comprehensive_rules::r500_4_mana_pools_empty::r500_4_mana_pools_empty()
                .in_set(Rule("500.4")),
            Attempt::<events::LoseUnspentMana>::resolved_by(
                comprehensive_rules::r106_4_lose_unspent_mana::r106_4_lose_unspent_mana,
            )
            .in_set(Rule("106.4")),
            comprehensive_rules::r504_1_draw_step::r504_1_draw_step().in_set(Rule("504.1")),
            comprehensive_rules::r714_3b_put_lore_counter::r714_3b_put_lore_counter()
                .in_set(Rule("714.3b")),
            comprehensive_rules::r717_4_roll_to_visit::r717_4_roll_to_visit().in_set(Rule("717.4")),
            history::bevy_systems::remember_step_start::remember_step_start,
        )
            .chain()
            .in_set(RuleSet::StepStarted),
    );
    app.add_systems(
        Update,
        (
            comprehensive_rules::r502_1_phasing::r502_1_phasing().in_set(Rule("502.1")),
            Attempt::<events::PhaseOut>::resolved_by(
                comprehensive_rules::r702_26b_phase_out::r702_26b_phase_out,
            )
            .in_set(Rule("702.26b")),
            Attempt::<events::PhaseIn>::resolved_by(
                comprehensive_rules::r702_26c_phase_in::r702_26c_phase_in,
            )
            .in_set(Rule("702.26c")),
            comprehensive_rules::r502_2_day_night::r502_2_day_night().in_set(Rule("502.2")),
            Attempt::<events::BecomesDay>::resolved_by(
                comprehensive_rules::r730_1_becomes_day::r730_1_becomes_day(),
            )
            .in_set(Rule("730.1")),
            rules::bevy_systems::hooks_on_did::hooks_on_did::<events::BecomesDay>
                .in_set(Rule("730.1")),
            Attempt::<events::BecomesNight>::resolved_by(
                comprehensive_rules::r730_1_becomes_night::r730_1_becomes_night(),
            )
            .in_set(Rule("730.1")),
            rules::bevy_systems::hooks_on_did::hooks_on_did::<events::BecomesNight>
                .in_set(Rule("730.1")),
            rules::bevy_systems::settle_events::settle_events.run_if(
                on_message::<Did<events::BecomesDay>>
                    .or_eager(on_message::<Did<events::BecomesNight>>),
            ),
            comprehensive_rules::r502_3_untap::r502_3_untap().in_set(Rule("502.3")),
            comprehensive_rules::r302_6_summoning_sickness::r302_6_summoning_sickness()
                .in_set(Rule("302.6")),
        )
            .chain()
            .in_set(RuleSet::StepStarted),
    );
    app.add_systems(
        Update,
        (plugins::bevy_systems::untap_system::untap_system(),)
            .after(RuleSet::StepStarted)
            .before(RuleSet::Cleanup),
    );
    app.add_systems(
        Update,
        (
            (
                comprehensive_rules::r506_1_combat_phase::r506_1_combat_phase()
                    .in_set(Rule("506.1")),
                comprehensive_rules::r506_2_defending_player::r506_2_defending_player()
                    .in_set(Rule("506.2")),
                plugins::bevy_systems::step_rule::step_rule(
                    r507_1_choose_defending_player,
                    "507.1",
                    "507.1",
                    Step::BeginningOfCombat,
                )
                .in_set(Rule("507.1")),
            )
                .chain(),
            comprehensive_rules::r506_4_leaves_the_battlefield::r506_4_leaves_the_battlefield
                .in_set(Rule("506.4")),
            comprehensive_rules::r511_3_end_of_combat_ends::r511_3_end_of_combat_ends()
                .in_set(Rule("511.3")),
            comprehensive_rules::r500_5_until_end_of_combat::r500_5_until_end_of_combat()
                .in_set(Rule("500.5")),
        )
            .in_set(RuleSet::StepStarted),
    );
    app.add_systems(
        Update,
        (
            comprehensive_rules::r510_4_combat_damage_steps::r510_4_combat_damage_steps().in_set(Rule("510.4")),
            comprehensive_rules::r510_1_r510_1a_r510_1b_r510_1c_r510_1d_r510_2_combat_damage::r510_1_r510_1a_r510_1b_r510_1c_r510_1d_r510_2_combat_damage().in_set(Rule("510.1")),
        )
            .chain()
            .after(
                comprehensive_rules::r506_4_leaves_the_battlefield::r506_4_leaves_the_battlefield,
            )
            .in_set(RuleSet::StepStarted),
    );
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
    use bevy::prelude::{App, Schedule, Update};

    use crate::Rule;

    use super::add_step_started_systems;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        add_step_started_systems(&mut app);

        assert_eq!(
            app.get_schedule(Update).map(Schedule::systems_len),
            Some(53)
        );
        for rule in ["500.4", "502.3", "701.26b", "506.4", "730.1"] {
            assert!(matches!(
                app.remove_systems_in_set(Update, Rule(rule), RemoveSystemsOnly),
                Ok(count) if count > 0
            ));
        }
    }
}
