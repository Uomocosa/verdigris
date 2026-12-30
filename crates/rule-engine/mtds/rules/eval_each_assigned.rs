use std::collections::HashMap;

use bevy::prelude::Entity;
use magic_vocabulary::logic::event::Event;

use crate::events;
use crate::rules;

pub fn eval_each_assigned<E: Event>(
    answers: &rules::Rules,
    filter: &rules::Condition,
    definition: &magic_vocabulary::logic::DefinitionRef,
    event: &E,
    proposal: Option<&HashMap<Entity, u32>>,
) -> bool {
    let Some(proposal) = proposal else {
        return false;
    };
    let Some(source) =
        event.arg(events::AssignCombatDamage::SOURCE).and_then(|value| value.entity())
    else {
        return false;
    };
    let definition: rules::Definition = rules::Condition::Defines(definition.clone()).into();
    answers
        .entities
        .iter()
        .filter(|candidate| {
            answers.eval_with_proposal(filter, event, Some(candidate.id()), Some(proposal), false)
        })
        .all(|candidate| {
            let target = candidate.id();
            answers.defines(
                &definition,
                &events::AssignCombatDamage {
                    target,
                    source,
                    amount: proposal.get(&target).copied().unwrap_or(0),
                },
            )
        })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::cards;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;

    use super::eval_each_assigned;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GARRUKS_COMPANION]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [companion] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARRUKS_COMPANION)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([companion]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([
            p1.pass_priority(),
            p2.declare_blockers([(bears, companion)]),
        ])?;
        game.app.update();
        let filter = rules::points_to::<cards::Blocking>(events::AssignCombatDamage::SOURCE);
        let assignment = events::AssignCombatDamage {
            target: *p2.id,
            source: *companion,
            amount: 3,
        };
        let definition = magic_vocabulary::LETHAL_DAMAGE.named().unwrap();
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let below_lethal = HashMap::from([(*bears, 1)]);
                assert!(!eval_each_assigned(
                    &answers,
                    &filter,
                    &definition,
                    &assignment,
                    Some(&below_lethal)
                ));
                let lethal = HashMap::from([(*bears, 2)]);
                assert!(eval_each_assigned(
                    &answers,
                    &filter,
                    &definition,
                    &assignment,
                    Some(&lethal)
                ));
                let empty_match = !rules::Condition::True;
                assert!(eval_each_assigned(
                    &answers,
                    &empty_match,
                    &definition,
                    &assignment,
                    Some(&lethal)
                ));
                assert!(!eval_each_assigned(
                    &answers,
                    &filter,
                    &definition,
                    &assignment,
                    None
                ));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn deathtouch_makes_one_damage_lethal() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(bears, rats)])])?;
        game.app.update();
        let filter = rules::points_to::<cards::Blocking>(events::AssignCombatDamage::SOURCE);
        let assignment = events::AssignCombatDamage {
            target: *p2.id,
            source: *rats,
            amount: 1,
        };
        let definition = magic_vocabulary::LETHAL_DAMAGE.named().unwrap();
        let one = HashMap::from([(*bears, 1)]);
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(eval_each_assigned(
                    &answers,
                    &filter,
                    &definition,
                    &assignment,
                    Some(&one)
                ));
            })
            .unwrap();
        Ok(())
    }
}
