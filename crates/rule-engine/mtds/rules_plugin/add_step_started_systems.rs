use crate::events;
use bevy::ecs::schedule::SystemCondition;
use bevy::prelude::{App, IntoScheduleConfigs, Update, on_message};

use crate::Attempt;
use crate::Did;
use crate::RuleSet;
use crate::comprehensive_rules;
use crate::history;
use crate::rules;

pub fn add_step_started_systems(app: &mut App) {
    app.add_systems(
        Update,
        (
            comprehensive_rules::r500_4_mana_pools_empty::r500_4_mana_pools_empty(),
            Attempt::<events::LoseUnspentMana>::resolved_by(
                comprehensive_rules::r106_4_lose_unspent_mana::r106_4_lose_unspent_mana,
            ),
            comprehensive_rules::r504_1_draw_step::r504_1_draw_step(),
            comprehensive_rules::r714_3b_put_lore_counter::r714_3b_put_lore_counter(),
            comprehensive_rules::r717_4_roll_to_visit::r717_4_roll_to_visit(),
            history::bevy_systems::remember_step_start::remember_step_start,
        )
            .chain()
            .in_set(RuleSet::StepStarted),
    );
    app.add_systems(
        Update,
        (
            comprehensive_rules::r502_1_phasing::r502_1_phasing(),
            Attempt::<events::PhaseOut>::resolved_by(
                comprehensive_rules::r702_26b_phase_out::r702_26b_phase_out,
            ),
            Attempt::<events::PhaseIn>::resolved_by(
                comprehensive_rules::r702_26c_phase_in::r702_26c_phase_in,
            ),
            comprehensive_rules::r502_2_day_night::r502_2_day_night(),
            Attempt::<events::BecomesDay>::resolved_by(
                comprehensive_rules::r730_1_becomes_day::r730_1_becomes_day(),
            ),
            rules::bevy_systems::hooks_on_did::hooks_on_did::<events::BecomesDay>,
            Attempt::<events::BecomesNight>::resolved_by(
                comprehensive_rules::r730_1_becomes_night::r730_1_becomes_night(),
            ),
            rules::bevy_systems::hooks_on_did::hooks_on_did::<events::BecomesNight>,
            rules::bevy_systems::settle_events::settle_events.run_if(
                on_message::<Did<events::BecomesDay>>
                    .or_eager(on_message::<Did<events::BecomesNight>>),
            ),
            comprehensive_rules::r502_3_untap::r502_3_untap(),
            comprehensive_rules::r302_6_summoning_sickness::r302_6_summoning_sickness(),
        )
            .chain()
            .in_set(RuleSet::StepStarted),
    );
    app.add_systems(
        Update,
        (Attempt::<events::Untap>::resolved_by(
            comprehensive_rules::r701_26b_untap::r701_26b_untap,
        ),)
            .after(RuleSet::StepStarted)
            .before(RuleSet::Cleanup),
    );
    app.add_systems(
        Update,
        (
            (
                comprehensive_rules::r506_1_combat_phase::r506_1_combat_phase(),
                comprehensive_rules::r506_2_defending_player::r506_2_defending_player(),
                comprehensive_rules::r507_1_choose_defending_player::r507_1_choose_defending_player(
                ),
            )
                .chain(),
            comprehensive_rules::r506_4_leaves_the_battlefield::r506_4_leaves_the_battlefield,
            comprehensive_rules::r511_3_end_of_combat_ends::r511_3_end_of_combat_ends(),
            comprehensive_rules::r500_5_until_end_of_combat::r500_5_until_end_of_combat(),
        )
            .in_set(RuleSet::StepStarted),
    );
    app.add_systems(
        Update,
        (
            comprehensive_rules::r510_4_combat_damage_steps::r510_4_combat_damage_steps(),
            comprehensive_rules::r510_1_r510_1a_r510_1b_r510_1c_r510_1d_r510_2_combat_damage::r510_1_r510_1a_r510_1b_r510_1c_r510_1d_r510_2_combat_damage(),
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
    use bevy::prelude::{App, Schedule, Update};

    use super::add_step_started_systems;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        add_step_started_systems(&mut app);

        assert_eq!(
            app.get_schedule(Update).map(Schedule::systems_len),
            Some(54)
        );
    }
}
