use crate::GameToBeDeleted;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::declarations;
use crate::events;
use crate::players;
use crate::rules;
use crate::rust;
use crate::turns;

pub fn validate_blockers(
    answers: &datalog::Answers,
    game: &GameToBeDeleted,
    player: players::PlayerId,
    assignments: &[actions::BlockAssignment],
) -> Result<(), Vec<actions::DeclarationWhy>> {
    let mut failures = datalog::TranslationFailures::default();
    let mut whys: Vec<actions::DeclarationWhy> = Vec::new();
    if game.turn().step() != Some(turns::Step::DeclareBlockers)
        || game.priority_holder().is_none_or(|holder| holder.id != player)
        || game.active_player().is_some_and(|active| active.id == player)
    {
        whys.push(actions::DeclarationWhy {
            creature: None,
            why: rules::Why::WrongTiming,
        });
    }
    declarations::Declarations::push_assignment_whys(
        answers,
        player,
        assignments,
        &mut failures,
        &mut whys,
    );
    let declaration = events::DeclareBlockers {
        blockers: assignments.iter().map(|a| a.blocker).collect(),
    };
    for why in rust::Evaluator::illegal_reasons(&answers.rules, &declaration, None) {
        if !whys.iter().any(|existing: &actions::DeclarationWhy| existing.why == why) {
            whys.push(actions::DeclarationWhy {
                creature: None,
                why,
            });
        }
    }
    for assignment in assignments {
        let count = assignments.iter().filter(|other| other.blocker == assignment.blocker).count();
        if answers.rules.value::<rules::BlocksPerCreature>(assignment.blocker).excess(count) > 0 {
            let why = actions::DeclarationWhy {
                creature: Some(assignment.blocker),
                why: rules::Why::BlocksMoreThanOne,
            };
            if !whys.contains(&why) {
                whys.push(why);
            }
        }
    }
    for candidate in answers.rules.entities.iter() {
        let candidate_id = candidate.id();
        let blocks_required_attacker =
            answers.rules.must_block_attacker(candidate_id).is_some_and(|attacker| {
                assignments.iter().any(|assignment| {
                    assignment.blocker == candidate_id && assignment.attacker == attacker
                })
            });
        if candidate.get::<cards::Creature>().is_some()
            && candidate.get::<cards::Controller>().is_some_and(|controller| **controller == player)
            && answers.rules.must_block_attacker(candidate_id).is_some_and(|attacker| {
                !blocks_required_attacker
                    && datalog::Solver::legality_or_illegal(
                        answers,
                        &events::DeclareBlocker {
                            blocker: candidate_id,
                            attacker,
                            player,
                        },
                        player,
                        &mut failures,
                    ) == Some(rules::Legality::Legal)
            })
        {
            whys.push(actions::DeclarationWhy {
                creature: Some(candidate_id),
                why: rules::Why::Required,
            });
        }
    }
    for candidate in answers.rules.entities.iter() {
        if candidate.get::<cards::Creature>().is_some()
            && candidate.get::<cards::Controller>().is_some_and(|controller| **controller == player)
            && answers.rules.required::<events::DeclareBlocker>(candidate.id())
            && !assignments.iter().any(|assignment| assignment.blocker == candidate.id())
            && declarations::Declarations::can_block_something(
                answers,
                player,
                candidate.id(),
                &mut failures,
            )
        {
            whys.push(actions::DeclarationWhy {
                creature: Some(candidate.id()),
                why: rules::Why::Required,
            });
        }
    }
    if whys.is_empty() { Ok(()) } else { Err(whys) }
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::GameToBeDeleted;
    use crate::actions;
    use crate::declarations;
    use crate::rules;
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
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers, game: GameToBeDeleted| {
                assert_eq!(
                    declarations::Declarations::validate_blockers(
                        &answers,
                        &game,
                        p2.id,
                        &[actions::BlockAssignment {
                            blocker: *bears_2,
                            attacker: *bears_1,
                        }]
                    ),
                    Ok(())
                );
                assert_eq!(
                    declarations::Declarations::validate_blockers(&answers, &game, p1.id, &[]),
                    Err(vec![actions::DeclarationWhy {
                        creature: None,
                        why: rules::Why::WrongTiming,
                    }])
                );
            })
            .unwrap();
        Ok(())
    }
}
