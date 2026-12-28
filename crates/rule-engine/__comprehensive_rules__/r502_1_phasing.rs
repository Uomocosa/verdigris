use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Entity, MessageWriter, Query, With};

use crate::Attempt;
use crate::BATTLEFIELD;
use crate::Game;
use crate::cards;
use crate::events;
use crate::keywords;
use crate::rules;
use crate::turns;
use crate::turns::traits::step_begins_ext::StepBeginsExt;
use crate::zones;

const CAUSE: rules::EventId = rules::EventId("502.1/phasing");

/// 502.1. First, all phased-in permanents with phasing that the active player controls phase out,
/// and all phased-out permanents that the active player controlled when they phased out phase in.
/// This all happens simultaneously. This turn-based action doesn’t use the stack. See rule 702.26,
/// “Phasing.”
///
/// # Notes
///
/// “Controlled when they phased out” is the player recorded on `PhasedOut` by 702.26b at the
/// moment of phasing out: a control-changing effect can end while the permanent is phased out
/// (702.26f), so its current controller then is not the player whose untap step phases it in,
/// and the layer pass’s transient revert of `Controller` to the entered-under player while
/// phased out must not be read here. Permanents phased out “until” an event (610.4, e.g. Teferi’s
/// Protection) are not distinguished here yet: they phase in on this step too, and 610.4a (“A
/// permanent phased out this way doesn’t phase in as a result of the turn-based action”) is J18.6.
/// The phase-in/out themselves are performed by 702.26b/702.26c, chained after this system and
/// before 502.3, so a permanent that phases in untaps in the same step and one that phases out does
/// not. 702.26n (“If a phased-out permanent phased out under the control of a player who has left
/// the game, that permanent phases in during the next untap step after that player’s next turn
/// would have begun.”) is J18.6: a recorded controller who has left simply never matches the active
/// player.
pub fn r502_1_phasing() -> ScheduleConfigs<ScheduleSystem> {
    phase_at_untap.run_if(turns::Step::Untap.begins())
}

fn phase_at_untap(
    mut phase_outs: MessageWriter<Attempt<events::PhaseOut>>,
    mut phase_ins: MessageWriter<Attempt<events::PhaseIn>>,
    game: Game,
    answers: rules::Rules,
    zones: zones::ZoneLookup,
    permanents: Query<
        (Entity, &cards::Controller, Option<&cards::PhasedOut>),
        With<cards::CardDefinition>,
    >,
    in_zones: Query<&zones::InZone>,
) {
    let Some(active_player) = game.active_player() else {
        return;
    };
    let mut to_phase_out: Vec<Entity> = Vec::new();
    let mut to_phase_in: Vec<Entity> = Vec::new();
    for (entity, controller, phased_out) in &permanents {
        if !in_zones.get(entity).is_ok_and(|in_zone| zones.contains(BATTLEFIELD, **in_zone)) {
            continue;
        }
        if let Some(recorded_controller) = phased_out {
            if **recorded_controller == active_player.id {
                to_phase_in.push(entity);
            }
        } else if **controller == active_player.id
            && answers
                .characteristics(entity, false)
                .keywords
                .iter()
                .any(|keyword| keyword.id == keywords::phasing().id)
        {
            to_phase_out.push(entity);
        }
    }
    bevy::log::trace!(
        target: "verdigris::502.1",
        active = ?active_player.id,
        to_phase_in = ?to_phase_in,
        to_phase_out = ?to_phase_out,
        "phasing at the untap step"
    );
    phase_outs.write_batch(to_phase_out.iter().copied().map(|permanent| {
        Attempt(events::PhaseOut {
            permanent,
            cause: CAUSE,
        })
    }));
    phase_ins.write_batch(to_phase_in.iter().copied().map(|permanent| {
        Attempt(events::PhaseIn {
            permanent,
            cause: CAUSE,
        })
    }));
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::DEFENDING_PLAYER;
    use crate::HAND;
    use crate::actions::Choice;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn phasing_goes_out_and_back_in_at_its_controllers_untap_step() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield_tapped([BREEZEKEEPER]), P2]);
        let [breezekeeper] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BREEZEKEEPER)?;
        assert!(
            !game.has::<cards::PhasedOut>(breezekeeper),
            "110.5b: enters phased in"
        );
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;
        assert!(
            game.is_tapped(breezekeeper),
            "still tapped at the end of its first turn"
        );
        assert!(
            !game.has::<cards::PhasedOut>(breezekeeper),
            "the opponent's untap step does not phase it out"
        );
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        assert!(
            game.has::<cards::PhasedOut>(breezekeeper),
            "502.1: phases out before its controller untaps"
        );
        assert!(
            game.card(breezekeeper).is_in(BATTLEFIELD).of(p1),
            "702.26d: no zone change"
        );
        assert!(
            game.is_tapped(breezekeeper),
            "a permanent that phases out does not untap in that step"
        );
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;
        assert!(
            game.has::<cards::PhasedOut>(breezekeeper),
            "the opponent's untap step does not phase it in"
        );
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        assert!(
            !game.has::<cards::PhasedOut>(breezekeeper),
            "502.1: phases in at its controller's next untap step"
        );
        assert!(
            !game.is_tapped(breezekeeper),
            "a permanent that phases in untaps in the same step (502.1 before 502.3)"
        );
        game.tick();
        assert!(
            game.has::<cards::OnBattlefield>(breezekeeper),
            "702.26c: treated as existing again"
        );
        Ok(())
    }

    #[test]
    fn a_phased_out_stolen_creature_phases_in_at_its_thiefs_untap_step() -> TestResult {
        fn drive_to_upkeep(
            game: &mut MockGame,
            [p1, p2, p3]: [TestPlayer; 3],
            active: TestPlayer,
        ) -> TestResult {
            let mut guard: u32 = 0;
            while !(*game.turn().active == *active.id && game.turn().step == turns::Step::Upkeep) {
                match game.pending_choice() {
                    Some(Choice::Pick(choice)) if choice.id == DEFENDING_PLAYER => {
                        if *choice.player == *p1.id {
                            game.play([p1.choose_defending_player(p2)])?;
                        } else if *choice.player == *p2.id {
                            game.play([p2.choose_defending_player(p1)])?;
                        } else {
                            game.play([p3.choose_defending_player(p1)])?;
                        }
                    }
                    _ => game.pass_priority()?,
                }
                guard = guard.saturating_add(1);
                assert!(guard < 500, "drive budget");
            }
            game.tick();
            Ok(())
        }
        use crate::events;

        let (mut game, [p1, p2, p3]) = MockGame::new([
            P1.hand([ACT_OF_TREASON, REALITY_RIPPLE]).mana_pool(mana![2, R, 1, U]),
            P2.battlefield([GRIZZLY_BEARS, BREEZEKEEPER]),
            P3,
        ]);
        let [treason] = game.player(p1).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
        let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [breezekeeper] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(BREEZEKEEPER)?;
        game.play([
            p1.cast(treason).targeting(bears).pass_priority(),
            p2.pass_priority(),
            p3.pass_priority(),
        ])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.get::<cards::Controller>(bears),
            Some(cards::Controller(p1.id)),
            "Act of Treason: P1 controls the creature"
        );
        let gains_at_treason = game.did_rows::<events::GainControl>().len();
        game.play([
            p1.cast(ripple).targeting(bears).pass_priority(),
            p2.pass_priority(),
            p3.pass_priority(),
        ])?;
        game.tick();
        assert!(game.has::<cards::PhasedOut>(bears), "702.26b status");
        assert_eq!(
            game.get::<cards::PhasedOut>(bears),
            Some(cards::PhasedOut(p1.id)),
            "502.1: the controller at the moment of phasing out is recorded"
        );
        assert_eq!(
            game.did_rows::<events::GainControl>().len(),
            gains_at_treason,
            "702.26d: phasing out announces no change of control"
        );
        drive_to_upkeep(&mut game, [p1, p2, p3], p2)?;
        assert!(
            game.has::<cards::PhasedOut>(bears) && game.has::<cards::PhasedOut>(breezekeeper),
            "502.1: bears stays out at P2's untap step; 702.26a: keeper phases out at its owner's"
        );
        drive_to_upkeep(&mut game, [p1, p2, p3], p3)?;
        assert!(
            game.has::<cards::PhasedOut>(bears),
            "502.1: P3's untap step does not phase it in either"
        );
        drive_to_upkeep(&mut game, [p1, p2, p3], p1)?;
        assert!(
            !game.has::<cards::PhasedOut>(bears) && game.has::<cards::PhasedOut>(breezekeeper),
            "502.1: bears phases in at recorded controller's untap step; keeper stays out"
        );
        game.tick();
        assert_eq!(
            game.get::<cards::Controller>(bears),
            Some(cards::Controller(p2.id)),
            "the until-end-of-turn control effect ended while it was phased out"
        );
        assert_eq!(
            game.did_rows::<events::GainControl>().len(),
            gains_at_treason,
            "702.26d: phasing in announces no change of control"
        );
        drive_to_upkeep(&mut game, [p1, p2, p3], p2)?;
        assert!(
            !game.has::<cards::PhasedOut>(breezekeeper),
            "702.26a: P2's creature phases in at its owner's next untap step"
        );
        Ok(())
    }
}
