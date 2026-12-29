use std::collections::BTreeMap;

use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Entity, MessageReader, MessageWriter, Query, ResMut, With, not, on_message};

use crate::LEGEND;
use crate::StateBasedActionsPerformed;
use crate::actions;
use crate::cards;
use crate::players;
use crate::rules;
use crate::zones;

const CAUSE: rules::EventId = rules::EventId("704.5j/legend-rule");

/// 704.5j If two or more legendary permanents with the same name are controlled by the same
/// player, that player chooses one of them, and the rest are put into their owners’ graveyards.
/// This is called the “legend rule.”
pub fn r704_5j_legend_rule() -> ScheduleConfigs<ScheduleSystem> {
    (
        put_the_rest_into_graveyards,
        ask_which_to_keep.run_if(not(on_message::<actions::Answered>)),
    )
        .chain()
}

fn ask_which_to_keep(
    mut asks: MessageWriter<actions::Ask>,
    permanents: Query<(Entity, &cards::Controller), With<cards::OnBattlefield>>,
    answers: rules::Rules,
) {
    let mut legendary_by_controller_and_name: BTreeMap<(players::PlayerId, String), Vec<Entity>> =
        BTreeMap::new();
    for (entity, controller) in permanents.iter() {
        let current = answers.characteristics(entity, false);
        if current.supertypes.contains(&cards::Supertype::Legendary) {
            legendary_by_controller_and_name
                .entry((**controller, current.name.as_str().to_owned()))
                .or_default()
                .push(entity);
        }
    }
    for ((controller, _), entities) in legendary_by_controller_and_name {
        if entities.len() < 2 {
            continue;
        }
        asks.write(actions::Ask(actions::Choice::Pick(actions::PickChoice {
            id: LEGEND,
            player: controller,
            source: None,
            among: actions::Candidates::Fixed(entities.into_iter().collect()),
            count: actions::Count::exactly(1),
            ordered: false,
        })));
    }
}

fn put_the_rest_into_graveyards(
    mut answers: MessageReader<actions::Answered>,
    mut burials: zones::MoveAnnouncer,
    mut performed: ResMut<StateBasedActionsPerformed>,
    permanents: Query<Entity, With<cards::OnBattlefield>>,
) {
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != LEGEND {
            continue;
        }
        let actions::Action::Choose(chosen) = &answered.answer else {
            continue;
        };
        for other in
            choice.fixed().into_iter().flatten().copied().filter(|other| !chosen.contains(other))
        {
            if permanents.get(other).is_err() {
                continue;
            }
            burials.to_graveyard(other, CAUSE);
        }
        **performed = true;
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::actions;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn legend_rule_keeps_the_chosen_permanent_and_buries_the_other() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.battlefield([ISAMARU_HOUND_OF_KONDA, ISAMARU_HOUND_OF_KONDA]),
            P2,
        ]);
        let [isamaru_1, isamaru_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISAMARU_HOUND_OF_KONDA)?;

        game.play([p1.pass_priority()])?;
        game.play([p1.keep_legendary(isamaru_1)])?;

        assert!(game.card(isamaru_1).is_in(BATTLEFIELD).of(p1));
        assert!(game.moved(isamaru_2).to(GRAVEYARD).of(p1));
        assert!(game.app.world().resource::<actions::PendingChoice>().is_none());
        Ok(())
    }

    #[test]
    fn two_players_choosing_legends_at_the_same_time_each_keep_the_chosen_one() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([ISAMARU_HOUND_OF_KONDA, ISAMARU_HOUND_OF_KONDA]),
            P2.battlefield([ISAMARU_HOUND_OF_KONDA, ISAMARU_HOUND_OF_KONDA]),
        ]);
        let [p1_keep, p1_bury] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISAMARU_HOUND_OF_KONDA)?;
        let [p2_keep, p2_bury] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(ISAMARU_HOUND_OF_KONDA)?;

        game.play([p1.pass_priority()])?;
        for _ in 0..4 {
            let Some(actions::Choice::Pick(choice)) = game.pending_choice() else {
                break;
            };
            if choice.player == p1.id {
                game.play([p1.keep_legendary(p1_keep)])?;
            } else {
                game.play([p2.keep_legendary(p2_keep)])?;
            }
        }

        assert!(game.card(p1_keep).is_in(BATTLEFIELD).of(p1));
        assert!(game.moved(p1_bury).to(GRAVEYARD).of(p1));
        assert!(game.card(p2_keep).is_in(BATTLEFIELD).of(p2));
        assert!(game.moved(p2_bury).to(GRAVEYARD).of(p2));
        assert!(game.app.world().resource::<actions::PendingChoice>().is_none());
        Ok(())
    }

    #[test]
    fn a_face_down_legendary_permanent_has_no_name_and_is_not_legendary() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([ISAMARU_HOUND_OF_KONDA])
                .hand([ISAMARU_HOUND_OF_KONDA, CYBER_CONVERSION])
                .mana_pool(mana![W, U, U]),
            P2,
        ]);
        let [isamaru_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ISAMARU_HOUND_OF_KONDA)?;
        let [isamaru_in_hand] =
            game.player(p1).cards_in(HAND).exactly::<1>(ISAMARU_HOUND_OF_KONDA)?;
        let [conversion] = game.player(p1).cards_in(HAND).exactly::<1>(CYBER_CONVERSION)?;
        let face_down_isamaru = *isamaru_on_battlefield;
        game.play([
            p1.cast(conversion).targeting(face_down_isamaru).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.cast(*isamaru_in_hand).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(
            game.card(isamaru_on_battlefield).is_in(BATTLEFIELD).of(p1),
            "708.2a: no name, no legend rule"
        );
        assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 2);
        assert_eq!(
            game.player(p1).cards_in(GRAVEYARD).matching(ISAMARU_HOUND_OF_KONDA).len(),
            0
        );
        assert!(game.app.world().resource::<actions::PendingChoice>().is_none());
        Ok(())
    }

    #[test]
    fn a_cant_be_destroyed_effect_does_not_save_the_other_legend() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.battlefield([
                ISAMARU_HOUND_OF_KONDA,
                ISAMARU_HOUND_OF_KONDA,
                TEST_SAFE_HAVEN,
            ]),
            P2,
        ]);
        let [isamaru_1, isamaru_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISAMARU_HOUND_OF_KONDA)?;

        game.play([p1.pass_priority()])?;
        game.play([p1.keep_legendary(isamaru_1)])?;

        assert!(game.card(isamaru_1).is_in(BATTLEFIELD).of(p1));
        assert!(game.moved(isamaru_2).to(GRAVEYARD).of(p1));
        Ok(())
    }
}
