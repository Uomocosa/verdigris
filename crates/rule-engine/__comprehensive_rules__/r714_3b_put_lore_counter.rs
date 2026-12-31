use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Entity, MessageWriter, Query, With};

use crate::Attempt;
use crate::GameToBeDeleted;
use crate::LORE;
use crate::cards;
use crate::events;
use crate::rules;
use crate::turns;
use crate::turns::traits::step_begins_ext::StepBeginsExt;

/// 714.3b As a player’s precombat main phase begins, that player puts a lore counter on each
/// Saga they control with one or more chapter abilities. This turn-based action doesn’t use
/// the stack.
pub fn r714_3b_put_lore_counter() -> ScheduleConfigs<ScheduleSystem> {
    put_a_lore_counter.run_if(turns::Step::PrecombatMain.begins())
}

fn put_a_lore_counter(
    mut puts: MessageWriter<Attempt<events::PutCounters>>,
    game: GameToBeDeleted,
    sagas: Query<(Entity, &cards::Controller), With<cards::OnBattlefield>>,
    answers: rules::Rules,
) {
    let Some(active_player) = game.active_player() else {
        return;
    };
    let mut sagas_with_chapters: Vec<Entity> = Vec::new();
    for (saga, controller) in &sagas {
        if **controller == active_player.id
            && answers
                .characteristics(saga, false)
                .triggered_abilities
                .iter()
                .any(|ability| ability.chapter_number().is_some())
        {
            sagas_with_chapters.push(saga);
        }
    }
    bevy::log::trace!(
        target: "verdigris::714.3b",
        sagas = ?sagas_with_chapters,
        "put a lore counter on each Saga the active player controls"
    );
    for saga in sagas_with_chapters {
        puts.write(Attempt(events::PutCounters {
            recipient: saga,
            kind: LORE,
            amount: 1,
        }));
    }
}

#[cfg(test)]
mod tests {
    use crate::LORE;
    use crate::counters;
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, HAND, MAIN_1};

    #[test]
    fn saga_chapters_trigger_in_order_over_turns() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([HISTORY_OF_BENALIA]).mana_pool(mana![1, W, W]), P2]);
        let [history_card] = game.player(p1).cards_in(HAND).exactly::<1>(HISTORY_OF_BENALIA)?;
        game.play([p1.cast(history_card).pass_priority(), p2.pass_priority()])?;
        let [history] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HISTORY_OF_BENALIA)?;
        let lore = |game: &MockGame| {
            game.get::<counters::Counters>(history).map_or(0, |held| held.get(LORE))
        };
        assert_eq!(lore(&game), 1, "714.3a: a Saga enters with a lore counter");
        assert_eq!(
            game.stack().count(),
            1,
            "714.2b: chapter I triggered on entry"
        );
        assert_eq!(
            game.player(p1).cards_in(BATTLEFIELD).matching(KNIGHT_TOKEN).len(),
            0
        );

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [knight_1] =
            game.player(p1).cards_in(BATTLEFIELD).matching(KNIGHT_TOKEN).exactly::<1>()?;
        assert_eq!(game.pt(knight_1), Some(crate::pt!(2, 2)));

        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p1.pass_to(MAIN_1), p2.pass_to(MAIN_1)])?;
        game.pass_priority()?;
        assert_eq!(
            lore(&game),
            2,
            "714.3b: a lore counter at each precombat main"
        );
        assert_eq!(game.stack().count(), 1, "714.2b: chapter II triggered");
        game.play([p2.pass_priority()])?;
        let [knight_1, knight_2] =
            game.player(p1).cards_in(BATTLEFIELD).matching(KNIGHT_TOKEN).exactly::<2>()?;
        assert_eq!(game.pt(knight_1), Some(crate::pt!(2, 2)));
        assert_eq!(game.pt(knight_2), Some(crate::pt!(2, 2)));

        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p1.pass_to(MAIN_1), p2.pass_to(MAIN_1)])?;
        game.pass_priority()?;
        assert_eq!(lore(&game), 3);
        assert_eq!(game.stack().count(), 1, "714.2b: chapter III triggered");
        assert_eq!(game.pt(knight_1), Some(crate::pt!(2, 2)));

        game.play([p2.pass_priority()])?;
        game.pass_priority()?;
        assert_eq!(
            game.pt(knight_1),
            Some(crate::pt!(4, 3)),
            "III: Knights get +2/+1"
        );
        assert_eq!(game.pt(knight_2), Some(crate::pt!(4, 3)));
        Ok(())
    }
}
