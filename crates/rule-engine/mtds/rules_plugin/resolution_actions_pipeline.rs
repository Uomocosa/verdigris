use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::{IntoSystem, ScheduleSystem};

use crate::Attempt;
use crate::Rule;
use crate::comprehensive_rules;
use crate::events;
use crate::rules;
use crate::sdk;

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
        comprehensive_rules::r701_20a_reveal_top::r701_20a_reveal_top(),
    )
        .chain();
    (
        (
            Attempt::<events::AddPhase>::resolved_by(
                comprehensive_rules::r500_8_add_phases::r500_8_add_phases,
            ),
            Attempt::<events::AddTurn>::resolved_by(
                comprehensive_rules::r500_7_extra_turns::r500_7_extra_turns,
            ),
            comprehensive_rules::r701_3_attach::r701_3_attach(),
            comprehensive_rules::r701_12d_exchange::r701_12d_exchange(),
            comprehensive_rules::r121_1_r121_2_draw::r121_1_r121_2_draw.in_set(Rule("121.1")),
            comprehensive_rules::r701_17a_mill::r701_17a_mill
                .pipe(sdk::bevy_systems::carry_events::carry_events::<events::Mill, magic_vocabulary::logic::Outcome>)
                .in_set(Rule("701.17a")),
            comprehensive_rules::r119_3_life_loss::r119_3_life_loss().in_set(Rule("119.3")),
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
        comprehensive_rules::r608_2d_choose_on_resolution::r608_2d_choose_on_resolution(),
        Attempt::<events::Search>::resolved_by(
            comprehensive_rules::r701_23a_r701_23b_r701_23e_search::r701_23a_r701_23b_r701_23e_search(),
        ),
        Attempt::<events::Shuffle>::resolved_by(
            comprehensive_rules::r701_24a_r701_24b_r701_24e_r701_24g_shuffle::r701_24a_r701_24b_r701_24e_r701_24g_shuffle,
        ),
        (
            Attempt::<events::ExileFromTop>::resolved_by(
                comprehensive_rules::r701_13a_exile_from_top::r701_13a_exile_from_top(),
            ),
            comprehensive_rules::r608_2g_put_rest_after_cast::r608_2g_put_rest_after_cast,
        )
            .chain(),
        (
            Attempt::<events::LookAtTop>::resolved_by(
                comprehensive_rules::r701_20e_look_at_top::r701_20e_look_at_top(),
            ),
            Attempt::<events::PutInLibrary>::resolved_by(
                comprehensive_rules::r401_4_put_in_library::r401_4_put_in_library,
            ),
        )
            .chain(),
        reveal,
        Attempt::<events::CastDuringResolution>::resolved_by(
            (
                comprehensive_rules::r702_88a_rebound::r702_88a_rebound(),
                comprehensive_rules::r702_35a_madness::r702_35a_madness(),
            )
                .chain(),
        ),
        Attempt::<events::Regenerate>::resolved_by(
            comprehensive_rules::r701_19a_regenerate::r701_19a_regenerate,
        ),
        (
            comprehensive_rules::r701_6a_counter::r701_6a_counter,
            Attempt::<events::Tap>::resolved_by(comprehensive_rules::r701_26a_tap::r701_26a_tap),
        ),
        Attempt::<events::CopySpell>::resolved_by(
            comprehensive_rules::r707_10_copy_spell::r707_10_copy_spell(),
        ),
        comprehensive_rules::r510_3a_combat_damage_triggers::r510_3a_combat_damage_triggers,
        comprehensive_rules::r608_2n_graveyard::r608_2n_graveyard,
        comprehensive_rules::r608_3a_permanent_enters::r608_3a_permanent_enters,
        comprehensive_rules::r729_2_merge::r729_2_merge(),
        comprehensive_rules::r701_7a_create_tokens::r701_7a_create_tokens,
        Attempt::<events::BeginTheGameOnTheBattlefield>::resolved_by(
            comprehensive_rules::r103_6a_begin_the_game_on_the_battlefield::r103_6a_begin_the_game_on_the_battlefield,
        ),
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
