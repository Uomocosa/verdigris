use bevy::prelude::Entity;

use crate::actions;
use crate::cards;
use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;

pub fn push_assignment_whys(
    answers: &datalog::Answers,
    player: players::PlayerId,
    assignments: &[actions::BlockAssignment],
    failures: &mut datalog::TranslationFailures,
    whys: &mut Vec<actions::DeclarationWhy>,
) {
    let is_controlled_creature = |blocker: Entity| {
        answers.rules.entities.get(blocker).is_ok_and(|entity| {
            entity.get::<cards::Creature>().is_some()
                && entity
                    .get::<cards::Controller>()
                    .is_some_and(|controller| **controller == player)
        })
    };
    let is_attacking = |attacker: Entity| {
        answers
            .rules
            .entities
            .get(attacker)
            .is_ok_and(|entity| entity.contains::<cards::Attacking>())
    };
    for assignment in assignments {
        if !is_attacking(assignment.attacker) {
            let why = actions::DeclarationWhy {
                creature: Some(assignment.attacker),
                why: rules::Why::NotAttacking,
            };
            if !whys.contains(&why) {
                whys.push(why);
            }
        }
        if !is_controlled_creature(assignment.blocker) {
            let why = actions::DeclarationWhy {
                creature: Some(assignment.blocker),
                why: rules::Why::NotYours,
            };
            if !whys.contains(&why) {
                whys.push(why);
            }
        }
        if let Some(rules::Legality::Illegal(reasons)) =
            datalog::Solver::legality_or_illegal_with_proposal(
                answers,
                &events::DeclareBlocker {
                    blocker: assignment.blocker,
                    attacker: assignment.attacker,
                    player,
                },
                player,
                failures,
                assignments,
            )
        {
            for why in reasons {
                let why = actions::DeclarationWhy {
                    creature: Some(assignment.blocker),
                    why,
                };
                if !whys.contains(&why) {
                    whys.push(why);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::actions;
    use crate::datalog;
    use crate::declarations;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears_1]),
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
        ])?;
        game.read_rules(|answers, _| {
            let mut failures = datalog::TranslationFailures::default();
            let mut whys = Vec::new();
            declarations::Declarations::push_assignment_whys(
                answers,
                p2.id,
                &[actions::BlockAssignment {
                    blocker: *bears_2,
                    attacker: *bears_1,
                }],
                &mut failures,
                &mut whys,
            );
            assert_eq!(whys, Vec::new());
        })
        .unwrap();
        Ok(())
    }
}
