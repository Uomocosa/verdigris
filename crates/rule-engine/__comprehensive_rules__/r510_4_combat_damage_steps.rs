use std::collections::BTreeSet;

use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, Has, ParamSet, Query, ResMut};

use crate::GameMutToBeDeleted;
use crate::cards;
use crate::events;
use crate::rules;
use crate::turns;
use crate::turns::traits::step_begins_ext::StepBeginsExt;
use crate::{FIRST_STRIKE_DAMAGE_STEP, REGULAR_DAMAGE_STEP};

/// 510.4. If at least one attacking or blocking creature has first strike (see rule 702.7) or
/// double strike (see rule 702.4) as the combat damage step begins, the only creatures that assign
/// combat damage in that step are those with first strike or double strike. After that step,
/// instead of proceeding to the end of combat step, the phase gets a second combat damage step.
/// The only creatures that assign combat damage in that step are the remaining attackers and
/// blockers that had neither first strike nor double strike as the first combat damage step began,
/// as well as the remaining attackers and blockers that currently have double strike. After that
/// step, the phase proceeds to the end of combat step.
///
/// # See also
///
/// 506.1. The combat phase has five steps, which proceed in order: beginning of combat, declare
/// attackers, declare blockers, combat damage, and end of combat. The declare blockers and combat
/// damage steps are skipped if no creatures are declared as attackers or put onto the battlefield
/// attacking (see rule 508.8). There are two combat damage steps if any attacking or blocking
/// creature has first strike (see rule 702.7) or double strike (see rule 702.4).
pub fn r510_4_combat_damage_steps() -> ScheduleConfigs<ScheduleSystem> {
    (
        the_first_combat_damage_step.run_if(turns::Step::CombatDamage.begins()),
        the_second_combat_damage_step.run_if(turns::Step::SecondCombatDamage.begins()),
    )
        .chain()
}

fn the_first_combat_damage_step(
    mut commands: Commands,
    mut game_and_answers: ParamSet<(GameMutToBeDeleted, rules::Rules)>,
    mut participants: ResMut<turns::CombatDamageParticipants>,
    combatants: Query<Entity, cards::InCombat>,
) {
    let with_first_or_double_strike: Vec<Entity> = {
        let answers = game_and_answers.p1();
        combatants
            .iter()
            .filter(|entity| {
                answers.defines(
                    &FIRST_STRIKE_DAMAGE_STEP,
                    &events::JoinCombatDamageStep { creature: *entity },
                )
            })
            .collect()
    };
    let does_a_second_step_happen = !with_first_or_double_strike.is_empty();
    let participants_this_step: BTreeSet<Entity> = if does_a_second_step_happen {
        with_first_or_double_strike.iter().copied().collect()
    } else {
        combatants.iter().collect()
    };
    if does_a_second_step_happen {
        game_and_answers.p0().add_step_after_this_one(turns::Step::SecondCombatDamage);
        for entity in &with_first_or_double_strike {
            commands.entity(*entity).insert(cards::HadFirstStrikeAsDamageBegan);
        }
    }
    **participants = participants_this_step;
}

fn the_second_combat_damage_step(
    mut participants: ResMut<turns::CombatDamageParticipants>,
    combatants: Query<(Entity, Has<cards::HadFirstStrikeAsDamageBegan>), cards::InCombat>,
    answers: rules::Rules,
) {
    let participants_this_step: BTreeSet<Entity> = combatants
        .iter()
        .filter(|(entity, had_first_strike)| {
            !had_first_strike
                || answers.defines(
                    &REGULAR_DAMAGE_STEP,
                    &events::JoinCombatDamageStep { creature: *entity },
                )
        })
        .map(|(entity, _)| entity)
        .collect();
    **participants = participants_this_step;
}

#[cfg(test)]
mod tests {

    use crate::BATTLEFIELD;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn a_creature_without_first_or_double_strike_deals_damage_only_in_the_second_step() -> TestResult
    {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([FENCING_ACE, GRIZZLY_BEARS]), P2]);
        let [ace] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FENCING_ACE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([ace, bears]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.turn().step, turns::Step::SecondCombatDamage);
        assert_eq!(game.life(p2), 19);

        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert_eq!(game.turn().step, turns::Step::EndOfCombat);
        assert_eq!(game.life(p2), 16);
        Ok(())
    }
}
