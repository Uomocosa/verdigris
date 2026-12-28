use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::MessageWriter;

use crate::Game;
use crate::actions;
use crate::rules;
use crate::turns;
use crate::turns::traits::step_begins_ext::StepBeginsExt;

const CAUSE: rules::EventId = rules::EventId("514.1/cleanup-discard");

/// 514.1. First, if the active player’s hand contains more cards than their maximum hand size
/// (normally seven), they discard enough cards to reduce their hand size to that number. This
/// turn-based action doesn’t use the stack.
pub fn r514_1_cleanup_discard() -> ScheduleConfigs<ScheduleSystem> {
    discard_to_maximum_hand_size.run_if(turns::Step::Cleanup.begins())
}

fn discard_to_maximum_hand_size(
    mut discards: MessageWriter<actions::DiscardRequest>,
    game: Game,
    answers: rules::Rules,
) {
    let Some(active_player) = game.active_player() else {
        return;
    };
    let maximum_hand_size = answers.value::<rules::MaximumHandSize>(*active_player.id);
    let excess = maximum_hand_size.excess(active_player.hand().len());
    if excess > 0 {
        discards.write(actions::DiscardRequest {
            player: active_player.id,
            count: u32::try_from(excess).unwrap_or(u32::MAX),
            cause: CAUSE,
        });
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::*;
    use crate::turns;
    use crate::{EXILE, GRAVEYARD, HAND};

    #[test]
    fn cleanup_with_empty_hand_discards_nothing() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1, P2]);
        game.play([p1.end_turn(), p2.end_turn()])?;

        assert_eq!(game.player(p1).cards_in(HAND).count(), 0);
        Ok(())
    }

    #[test]
    fn active_player_discards_excess_cards_in_cleanup() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
                MURDER,
                DIVINATION,
                CANCEL,
                DISPEL,
                MIND_ROT,
                DOOM_BLADE,
            ]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        assert_eq!(game.turn().number, 1);
        assert_eq!(game.turn().step, turns::Step::Cleanup);
        game.play([p1.discard([bears])])?;
        assert_eq!(game.turn().number, 2);
        assert_eq!(game.turn().active, p2.id);
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        assert_eq!(game.player(p1).cards_in(HAND).count(), 7);
        Ok(())
    }

    #[test]
    fn a_madness_card_discarded_in_cleanup_is_exiled_and_its_trigger_reopens_cleanup() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
                MURDER,
                DIVINATION,
                CANCEL,
                DISPEL,
                MIND_ROT,
                FIERY_TEMPER,
            ]),
            P2,
        ]);
        let [temper] = game.player(p1).cards_in(HAND).exactly::<1>(FIERY_TEMPER)?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        assert_eq!(game.turn().step, turns::Step::Cleanup);

        game.play([p1.discard([temper])])?;

        assert!(
            game.moved(temper).to(EXILE).of(p1),
            "702.35a: discarded at cleanup (514.1), exiled instead of put into the graveyard"
        );
        assert_eq!(
            game.stack().count(),
            1,
            "514.3a: the madness trigger is waiting to be put on the stack"
        );
        assert_eq!(
            game.priority().holder,
            Some(p1.id),
            "514.3a: the active player gets priority"
        );

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.decline()])?;

        assert!(
            game.moved(temper).to(GRAVEYARD).of(p1),
            "702.35a: the trigger resolves and puts it into the graveyard"
        );
        assert_eq!(
            game.turn().step,
            turns::Step::Cleanup,
            "514.3a: another cleanup step begins"
        );
        assert_eq!(game.turn().number, 1);
        Ok(())
    }

    #[test]
    fn reliquary_tower_removes_the_cleanup_discard() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([RELIQUARY_TOWER]).hand([
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
                MURDER,
                DIVINATION,
                CANCEL,
                DISPEL,
                MIND_ROT,
                DOOM_BLADE,
            ]),
            P2,
        ]);
        game.play([p1.end_turn(), p2.end_turn()])?;

        assert_eq!(game.player(p1).cards_in(HAND).count(), 8);
        Ok(())
    }
}
