use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageWriter, Query, With};

use crate::Attempt;
use crate::BATTLEFIELD;
use crate::GameToBeDeleted;
use crate::cards;
use crate::effects;
use crate::events;
use crate::players;
use crate::rules;
use crate::turns;
use crate::turns::traits::step_begins_ext::StepBeginsExt;
use crate::zones;
use magic_vocabulary::logic;
use magic_vocabulary::terms;

const CAUSE: rules::EventId = rules::EventId("502.1/phasing");

/// 502.1. First, all phased-in permanents with phasing that the active player controls phase out,
/// and all phased-out permanents that the active player controlled when they phased out phase in.
/// This all happens simultaneously. This turn-based action doesn’t use the stack. See rule 702.26,
/// “Phasing.”
///
/// # Notes
///
/// “Controlled when they phased out” is the player recorded on `PhasedOut` by 702.26b at the
/// moment of phasing out. A permanent phases out here when a turn-based ability it carries
/// (`turn_based(beginning_of(UNTAP).of(YOU), phase_out(THIS))`, 702.26a) names this moment for
/// its controller; the effect is performed as written, never by matching the keyword's ID.
/// Equal turn-based abilities of one permanent are performed once: 702.26p “Multiple
/// instances of phasing on the same permanent are redundant.”
/// A control-changing effect can end while the permanent is phased out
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
    mut commands: Commands,
    mut phase_ins: MessageWriter<Attempt<events::PhaseIn>>,
    game: GameToBeDeleted,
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
    let mut to_phase_out: Vec<(Entity, effects::TurnBased)> = Vec::new();
    let mut to_phase_in: Vec<Entity> = Vec::new();
    for (entity, controller, phased_out) in &permanents {
        if !in_zones.get(entity).is_ok_and(|in_zone| zones.contains(BATTLEFIELD, **in_zone)) {
            continue;
        }
        if let Some(recorded_controller) = phased_out {
            if **recorded_controller == active_player.id {
                to_phase_in.push(entity);
            }
        } else {
            for ability in answers.characteristics(entity, false).turn_based_abilities {
                if at_this_untap(&ability.moment, **controller, active_player.id)
                    && !to_phase_out
                        .iter()
                        .any(|(permanent, held)| *permanent == entity && *held == ability)
                {
                    to_phase_out.push((entity, ability));
                }
            }
        }
    }
    bevy::log::trace!(
        target: "verdigris::502.1",
        active = ?active_player.id,
        to_phase_in = ?to_phase_in,
        to_phase_out = ?to_phase_out.iter().map(|(permanent, _)| permanent).collect::<Vec<_>>(),
        "phasing at the untap step"
    );
    for (permanent, ability) in to_phase_out {
        let context = events::AbilityContext {
            spell_or_ability: permanent,
        };
        let mut effect_context = rules::EffectContext::for_event(&context, &answers, &[], &[]);
        if !ability.cause.is_empty() {
            effect_context.cause = ability.cause;
        }
        rules::EffectPerformer.perform_and_write(
            &ability.then,
            &effect_context,
            &mut commands,
            &[],
        );
    }
    phase_ins.write_batch(to_phase_in.iter().copied().map(|permanent| {
        Attempt(events::PhaseIn {
            permanent,
            cause: CAUSE,
        })
    }));
}

fn at_this_untap(
    moment: &terms::TriggerEvent,
    controller: players::PlayerId,
    active_player: players::PlayerId,
) -> bool {
    match moment {
        terms::TriggerEvent::BeginningOfStep(logic::Step::Untap, logic::Players::All) => true,
        terms::TriggerEvent::BeginningOfStep(logic::Step::Untap, logic::Players::You) => {
            controller == active_player
        }
        terms::TriggerEvent::BeginningOfStep(logic::Step::Untap, logic::Players::Opponents) => {
            controller != active_player
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::cards;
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
}
