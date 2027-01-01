use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::{IntoSystem, ScheduleSystem};

use crate::Attempt;
use crate::Rule;
use crate::comprehensive_rules;
use crate::events;
use crate::plugins;
use crate::rules;

pub fn resolution_actions_pipeline() -> ScheduleConfigs<ScheduleSystem> {
    let reveal = (
        rules::bevy_systems::trace_attempt::trace_attempt::<events::RevealTop>,
        comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::
            r614_1a_r614_5_r616_1_replacement_effects::<events::RevealTop>,
        rules::bevy_systems::trace_resolve::trace_resolve::<events::RevealTop>,
        rules::bevy_systems::trace_attempt::trace_attempt::<events::Reveal>,
        comprehensive_rules::r614_1a_r614_5_r616_1_replacement_effects::
            r614_1a_r614_5_r616_1_replacement_effects::<events::Reveal>,
        rules::bevy_systems::trace_resolve::trace_resolve::<events::Reveal>,
        comprehensive_rules::r701_20a_reveal_top::r701_20a_reveal_top().in_set(Rule("701.20a")),
    )
        .chain();
    (
        (
            Attempt::<events::AddPhase>::resolved_by(
                comprehensive_rules::r500_8_add_phases::r500_8_add_phases,
            ) .in_set(Rule("500.8")),
            Attempt::<events::AddTurn>::resolved_by(
                comprehensive_rules::r500_7_extra_turns::r500_7_extra_turns,
            ) .in_set(Rule("500.7")),
            comprehensive_rules::r701_3_attach::r701_3_attach().in_set(Rule("701.3")),
            comprehensive_rules::r701_12d_exchange::r701_12d_exchange().in_set(Rule("701.12d")),
            comprehensive_rules::r121_1_r121_2_draw::r121_1_r121_2_draw.in_set(Rule("121.1")),
            plugins::bevy_systems::event_rule::event_rule(magic_rules::comprehensive_rules::r701_17a_mill::r701_17a_mill)
                .pipe(plugins::bevy_systems::carry_events::carry_events::<events::Mill, magic_vocabulary::logic::Outcome>()) .in_set(Rule("701.17a")),
            (
                plugins::bevy_systems::life_rule::life_rule(
                    magic_rules::comprehensive_rules::r119_3_life_loss::r119_3_life_loss,
                )
                .pipe(plugins::bevy_systems::carry_life_changes::carry_life_changes::<
                    magic_vocabulary::logic::Outcome,
                >())
                .in_set(Rule("119.3")),
                plugins::bevy_systems::apply_followed_losses::apply_followed_losses,
            ),
        )
            .chain(),
        (
            comprehensive_rules::r701_9b_choose_discards::r701_9b_choose_discards() .in_set(Rule("701.9b")),
            Attempt::<events::Discard>::resolved_by(
                comprehensive_rules::r701_9a_discard::r701_9a_discard,
            ) .in_set(Rule("701.9a")),
        )
            .chain(),
        comprehensive_rules::r701_21a_sacrifice::r701_21a_sacrifice().in_set(Rule("701.21a")),
        comprehensive_rules::r608_2d_choose_on_resolution::r608_2d_choose_on_resolution() .in_set(Rule("608.2d")),
        Attempt::<events::Search>::resolved_by(
            comprehensive_rules::r701_23a_r701_23b_r701_23e_search::r701_23a_r701_23b_r701_23e_search(),
        ) .in_set(Rule("701.23a")),
        Attempt::<events::Shuffle>::resolved_by(
            comprehensive_rules::r701_24a_r701_24b_r701_24e_r701_24g_shuffle::r701_24a_r701_24b_r701_24e_r701_24g_shuffle,
        ) .in_set(Rule("701.24a")),
        (
            Attempt::<events::ExileFromTop>::resolved_by(
                comprehensive_rules::r701_13a_exile_from_top::r701_13a_exile_from_top(),
            ) .in_set(Rule("701.13a")),
            comprehensive_rules::r608_2g_put_rest_after_cast::r608_2g_put_rest_after_cast .in_set(Rule("608.2g")),
        )
            .chain(),
        (
            Attempt::<events::LookAtTop>::resolved_by(
                comprehensive_rules::r701_20e_look_at_top::r701_20e_look_at_top(),
            ) .in_set(Rule("701.20e")),
            Attempt::<events::PutInLibrary>::resolved_by(
                comprehensive_rules::r401_4_put_in_library::r401_4_put_in_library,
            ) .in_set(Rule("401.4")),
        )
            .chain(),
        reveal,
        Attempt::<events::CastDuringResolution>::resolved_by(
            (
                comprehensive_rules::r702_88a_rebound::r702_88a_rebound().in_set(Rule("702.88a")),
                comprehensive_rules::r702_35a_madness::r702_35a_madness().in_set(Rule("702.35a")),
            )
                .chain(),
        ),
        Attempt::<events::Regenerate>::resolved_by(
            comprehensive_rules::r701_19a_regenerate::r701_19a_regenerate,
        ) .in_set(Rule("701.19a")),
        (
            comprehensive_rules::r701_6a_counter::r701_6a_counter.in_set(Rule("701.6a")),
            Attempt::<events::Tap>::resolved_by(plugins::bevy_systems::event_rule::event_rule(magic_rules::comprehensive_rules::r701_26a_tap::r701_26a_tap).pipe(plugins::bevy_systems::carry_taps_untaps::carry_taps_untaps::<events::Tap, magic_vocabulary::logic::Outcome, _>(|tap: &events::Tap| tap.permanent, false)).in_set(Rule("701.26a"))),
        ),
        Attempt::<events::CopySpell>::resolved_by(
            comprehensive_rules::r707_10_copy_spell::r707_10_copy_spell(),
        ) .in_set(Rule("707.10")),
        comprehensive_rules::r510_3a_combat_damage_triggers::r510_3a_combat_damage_triggers .in_set(Rule("510.3a")),
        comprehensive_rules::r608_2n_graveyard::r608_2n_graveyard.in_set(Rule("608.2n")),
        comprehensive_rules::r608_3a_permanent_enters::r608_3a_permanent_enters.in_set(Rule("608.3a")),
        comprehensive_rules::r729_2_merge::r729_2_merge().in_set(Rule("729.2")),
        comprehensive_rules::r701_7a_create_tokens::r701_7a_create_tokens.in_set(Rule("701.7a")),
        Attempt::<events::BeginTheGameOnTheBattlefield>::resolved_by(
            comprehensive_rules::r103_6a_begin_the_game_on_the_battlefield::r103_6a_begin_the_game_on_the_battlefield,
        ) .in_set(Rule("103.6a")),
        (comprehensive_rules::r608_3e_cannot_enter::r608_3e_cannot_enter.in_set(Rule("608.3e")),).chain(),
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
