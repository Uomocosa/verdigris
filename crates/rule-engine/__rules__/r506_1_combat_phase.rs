use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::Query;

use crate::history;
use crate::turns;
use crate::turns::traits::step_begins_ext::StepBeginsExt;

/// 506.1. The combat phase has five steps, which proceed in order: beginning of combat, declare
/// attackers, declare blockers, combat damage, and end of combat. The declare blockers and combat
/// damage steps are skipped if no creatures are declared as attackers or put onto the battlefield
/// attacking (see rule 508.8). There are two combat damage steps if any attacking or blocking
/// creature has first strike (see rule 702.7) or double strike (see rule 702.4).
pub fn r506_1_combat_phase() -> ScheduleConfigs<ScheduleSystem> {
    remember_combat_start.run_if(turns::Step::BeginningOfCombat.begins())
}

fn remember_combat_start(mut histories: Query<&mut history::GameHistory>) {
    if let Ok(mut history) = histories.single_mut() {
        history.combat_start_seq = history.next_seq;
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::events;
    use crate::history;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn the_combat_window_starts_at_the_beginning_of_combat() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([UPWELLING])
                .hand([LIGHTNING_BOLT, LIGHTNING_BOLT])
                .mana_pool(mana![R, R]),
            P2,
        ]);
        let [bolt_1, bolt_2] = game.player(p1).cards_in(HAND).exactly::<2>(LIGHTNING_BOLT)?;

        game.play([
            p1.cast(bolt_1).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.pass_to(turns::Step::BeginningOfCombat),
            p2.pass_to(turns::Step::BeginningOfCombat),
        ])?;
        game.play([
            p1.cast(bolt_2).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;

        let Some(history) = game
            .app
            .world()
            .iter_entities()
            .find_map(|entity| entity.get::<history::GameHistory>())
        else {
            panic!("the game has one history entity");
        };
        let cast_seqs: Vec<u32> = game
            .did_rows::<events::Cast>()
            .into_iter()
            .filter(|row| row.arg == *events::Cast::CASTER)
            .map(|row| row.seq)
            .collect();
        assert_eq!(cast_seqs.len(), 2);
        assert!(cast_seqs[0] < history.combat_start_seq);
        assert!(cast_seqs[1] >= history.combat_start_seq);
        Ok(())
    }
}
