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
    use crate::cards;
    use crate::datalog;
    use crate::declarations;
    use crate::events;
    use crate::players;
    use crate::rules;
    use crate::rust;
    use crate::testing;
    use crate::testing::*;
    use crate::turns;
    use bevy::prelude::Entity;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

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

    #[test]
    fn assign_combat_damage_restrictions_translate() -> TestResult {
        let assign = events::AssignCombatDamage {
            target: Entity::PLACEHOLDER,
            source: Entity::PLACEHOLDER,
            amount: 3,
        };
        let assign_card = rules::ArgRef::Arg(events::AssignCombatDamage::TARGET);
        let assign_holder = rules::ArgRef::Arg(events::AssignCombatDamage::SOURCE);
        let assign_candidate =
            datalog::Solver::candidate_for::<events::AssignCombatDamage>()[0].head.clone();
        let through_lookup = rules::Rules::base_restrictions::<events::AssignCombatDamage>();
        let expected = [events::assign_combat_damage::NOT_A_BLOCKER.restriction(
            !!rules::points_to::<cards::Blocking>(events::AssignCombatDamage::SOURCE)
                .of(events::AssignCombatDamage::TARGET),
        )];
        assert_eq!(through_lookup.len(), expected.len());
        for (left, right) in through_lookup.iter().zip(expected.iter()) {
            assert_eq!(left.id, right.id);
            assert_eq!(left.condition, right.condition);
            assert_eq!(left.unwaivable, right.unwaivable);
        }
        for restriction in through_lookup {
            assert!(
                datalog::Solver::translatable_restriction(
                    &assign,
                    &restriction,
                    &assign_card,
                    &assign_holder,
                    &assign_candidate,
                ),
                "AssignCombatDamage restriction {:?} must translate",
                restriction.id
            );
        }
        let (mut game, [p1, p2]) = testing::MockGame::new([
            testing::P1.battlefield([TYPHOID_RATS]),
            testing::P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [blocker, bystander] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(blocker, rats)])])?;
        game.read_rules(|answers, _legal| {
            let facts =
                datalog::Solver::project_facts(answers, players::PlayerId(*p1));
            let violates = |target: Entity, source: Entity| {
                let event = events::AssignCombatDamage {
                    target,
                    source,
                    amount: 1,
                };
                let program =
                    datalog::Solver::build_program(answers, &event).unwrap();
                program.evaluate(&facts).unwrap().contains(
                    &datalog::Solver::VIOLATES,
                    &[
                        Value::Sym(*events::AssignCombatDamage::ID),
                        Value::Entity(target.to_bits()),
                        Value::Entity(source.to_bits()),
                        Value::Sym(events::assign_combat_damage::NOT_A_BLOCKER.card),
                    ],
                )
            };
            assert!(
                !violates(*blocker, *rats),
                "a blocked attacker assigning damage to the blocker blocking it passes ONLY_BLOCKERS"
            );
            assert!(
                violates(*bystander, *rats),
                "a blocked attacker assigning damage to a creature that is not blocking it violates ONLY_BLOCKERS"
            );
            assert!(
                rust::Evaluator::legal(&answers.rules, &events::AssignCombatDamage {
                    target: *blocker,
                    source: *rats,
                    amount: 1,
                }),
                "sanity: the eval path agrees the blocker is a legal target"
            );
            assert!(
                !rust::Evaluator::legal(&answers.rules, &events::AssignCombatDamage {
                    target: *p2,
                    source: *rats,
                    amount: 1,
                }),
                "a blocked attacker without trample assigning damage to the defending player violates ONLY_BLOCKERS"
            );
        })
        .unwrap();
        Ok(())
    }
}
