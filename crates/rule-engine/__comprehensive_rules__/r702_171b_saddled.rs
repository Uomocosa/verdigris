use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::Query;

use crate::SADDLED;
use crate::cards;
use crate::turns;
use crate::turns::traits::step_begins_ext::StepBeginsExt;

/// 702.171b Saddled is a designation that has no rules meaning other than to act as a marker that
/// spells and abilities can identify. Only permanents can be or become saddled. Once a permanent
/// has become saddled, it stays saddled until the end of the turn or it leaves the battlefield.
/// Being saddled is not a part of the permanent’s copiable values.
///
/// # See also
///
/// 514.2. Second, the following actions happen simultaneously: all damage marked on permanents
/// (including phased-out permanents) is removed and all “until end of turn” and “this turn” effects
/// end. This turn-based action doesn’t use the stack.
///
/// # Notes
///
/// The “leaves the battlefield” half needs no code here: `zones::move_object` removes
/// `Designations` from the object that left and spawns the new object without them. Being
/// saddled is not part of the permanent’s copiable values because `Designations` is not among
/// the characteristics a copy takes; no rule copies a permanent’s designations. Cleanup
/// removes saddled from a phased-out permanent too: 702.171b says it "stays saddled until the
/// end of the turn or it leaves the battlefield", and the end-of-turn half is time-based, so
/// phasing out does not extend it; untested while phased out.
pub fn r702_171b_saddled() -> ScheduleConfigs<ScheduleSystem> {
    remove_saddled_at_cleanup.run_if(turns::Step::Cleanup.begins())
}

fn remove_saddled_at_cleanup(mut saddled: Query<&mut cards::Designations>) {
    for mut held in &mut saddled {
        held.remove(SADDLED);
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::SADDLED;
    use crate::actions;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn saddled_expires_at_cleanup_and_is_gone_when_the_permanent_leaves_the_battlefield()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([ALACRIAN_JAGUAR, ALACRIAN_JAGUAR, GRIZZLY_BEARS]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [jaguar_1, jaguar_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ALACRIAN_JAGUAR)?;
        let jaguar = jaguar_1;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

        game.play([p1.activate_ability(jaguar.activated_ability())])?;
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        game.tick();
        game.tick();
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        assert!(
            game.get::<cards::Designations>(jaguar).is_some_and(|held| held.contains(SADDLED)),
            "702.171a: the Jaguar is saddled this turn"
        );

        game.play([p1.activate_ability(jaguar_2.activated_ability())])?;
        game.act(p1, actions::Action::Choose(vec![jaguar_1.into()]))?;
        game.tick();
        game.tick();
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        assert!(game.is_tapped(jaguar_1));
        assert!(
            game.get::<cards::Designations>(jaguar_2).is_some_and(|held| held.contains(SADDLED)),
            "702.171a: the second Jaguar is saddled by the first"
        );

        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(jaguar_2).pass_priority(),
        ])?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.tick();
        game.tick();
        assert!(game.moved(jaguar_2).to(GRAVEYARD).of(p1));
        let [jaguar_buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ALACRIAN_JAGUAR)?;
        assert!(
            game.get::<cards::Designations>(jaguar_buried)
                .is_none_or(|held| !held.contains(SADDLED)),
            "702.171b: it leaves the battlefield, so the card in the graveyard is not saddled"
        );

        game.play([p1.end_turn(), p2.end_turn()])?;
        assert!(
            game.get::<cards::Designations>(jaguar_1).is_none_or(|held| !held.contains(SADDLED)),
            "702.171b: saddled stays until the end of the turn, and no longer"
        );
        Ok(())
    }

    #[test]
    fn a_jaguar_destroyed_in_response_to_its_saddle_ability_is_not_saddled_in_the_graveyard()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([ALACRIAN_JAGUAR, GRIZZLY_BEARS]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [jaguar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALACRIAN_JAGUAR)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

        game.play([p1.activate_ability(jaguar.activated_ability())])?;
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        game.tick();
        game.tick();
        assert!(
            game.is_tapped(bears),
            "702.171a: the cost was paid to activate saddle"
        );

        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(jaguar).pass_priority(),
        ])?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.tick();
        game.tick();

        assert!(game.moved(jaguar).to(GRAVEYARD).of(p1));
        assert!(game.stack().is_empty());
        let [jaguar_buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ALACRIAN_JAGUAR)?;
        assert!(
            game.get::<cards::Designations>(jaguar_buried)
                .is_none_or(|held| !held.contains(SADDLED)),
            "702.171b: only permanents can be or become saddled, and the Jaguar is a card in the graveyard"
        );
        assert!(
            game.get::<cards::Designations>(jaguar).is_none_or(|held| !held.contains(SADDLED)),
            "702.171b: only permanents can be or become saddled, and the old Jaguar object left the battlefield"
        );
        Ok(())
    }
}
