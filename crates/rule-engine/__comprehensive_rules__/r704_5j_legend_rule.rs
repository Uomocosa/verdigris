use bevy::ecs::schedule::ScheduleConfigs;
use bevy::ecs::system::ScheduleSystem;

use crate::LEGEND;
use crate::rules;
use crate::sdk;
use crate::sdk::traits::cards::Cards;
use crate::sdk::traits::permanent_list::PermanentList;

const CAUSE: rules::EventId = rules::EventId("704.5j/legend-rule");

/// 704.5j If two or more legendary permanents with the same name are controlled by the same
/// player, that player chooses one of them, and the rest are put into their owners’ graveyards.
/// This is called the “legend rule.”
pub fn r704_5j_legend_rule() -> ScheduleConfigs<ScheduleSystem> {
    sdk::Adapter::state_based(legend_rule, LEGEND, CAUSE)
}

fn legend_rule(game: &sdk::GameView, player: sdk::PlayerId) -> Result<sdk::Outcome, sdk::Waiting> {
    let mut rest = sdk::Outcome::nothing();
    for copies in game.permanents_of(player).legendary().same_name() {
        let keep = game.ask(player, &sdk::Question::choose(1).among(&copies))?;
        rest = rest.plus(&copies.except(keep).put_into(sdk::Destination::Graveyard));
    }
    Ok(rest)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::LEGEND;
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
            if choice.id != LEGEND {
                break;
            }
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
    fn one_player_with_two_pairs_of_legends_is_asked_once_for_each_pair() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.battlefield([
                ISAMARU_HOUND_OF_KONDA,
                ISAMARU_HOUND_OF_KONDA,
                ROGRAKH_SON_OF_ROHGAHH,
                ROGRAKH_SON_OF_ROHGAHH,
            ]),
            P2,
        ]);
        let [isamaru_keep, isamaru_bury] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISAMARU_HOUND_OF_KONDA)?;
        let [rograkh_keep, rograkh_bury] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ROGRAKH_SON_OF_ROHGAHH)?;

        game.play([p1.pass_priority()])?;
        let mut asked: Vec<BTreeSet<Entity>> = Vec::new();
        let mut asked_labels: Vec<&str> = Vec::new();
        for _ in 0..6 {
            let Some(actions::Choice::Pick(choice)) = game.pending_choice() else {
                break;
            };
            if choice.id != LEGEND {
                break;
            }
            let Some(among) = choice.fixed() else { break };
            asked.push(among.iter().copied().collect());
            asked_labels.push(if among.contains(&Entity::from(isamaru_keep)) {
                "isamaru"
            } else if among.contains(&Entity::from(rograkh_keep)) {
                "rograkh"
            } else {
                "other"
            });
            if among.contains(&Entity::from(isamaru_keep)) {
                game.play([p1.keep_legendary(isamaru_keep)])?;
            } else if among.contains(&Entity::from(rograkh_keep)) {
                game.play([p1.keep_legendary(rograkh_keep)])?;
            } else {
                break;
            }
        }

        assert_eq!(
            asked.len(),
            2,
            "each pair of legends is asked about once: {asked_labels:?}"
        );
        assert_ne!(asked[0], asked[1]);
        assert!(asked.contains(&BTreeSet::from([
            Entity::from(isamaru_keep),
            Entity::from(isamaru_bury)
        ])));
        assert!(asked.contains(&BTreeSet::from([
            Entity::from(rograkh_keep),
            Entity::from(rograkh_bury)
        ])));
        assert!(game.card(isamaru_keep).is_in(BATTLEFIELD).of(p1));
        assert!(game.card(rograkh_keep).is_in(BATTLEFIELD).of(p1));
        assert!(game.moved(isamaru_bury).to(GRAVEYARD).of(p1));
        assert!(game.moved(rograkh_bury).to(GRAVEYARD).of(p1));
        let [isamaru_buried] =
            game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ISAMARU_HOUND_OF_KONDA)?;
        let [rograkh_buried] =
            game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ROGRAKH_SON_OF_ROHGAHH)?;
        game.play([p1.arrange_graveyard([isamaru_buried, rograkh_buried])])?;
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
