use bevy::prelude::Entity;

use crate::GameToBeDeleted;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;
use crate::rust;
use crate::turns;

pub fn validate_attackers(
    answers: &datalog::Answers,
    game: &GameToBeDeleted,
    player: players::PlayerId,
    attackers: &[Entity],
) -> Result<(), Vec<actions::DeclarationWhy>> {
    let mut failures = datalog::TranslationFailures::default();
    let mut whys: Vec<actions::DeclarationWhy> = Vec::new();
    if game.turn().step() != Some(turns::Step::DeclareAttackers)
        || game.priority_holder().is_none_or(|holder| holder.id != player)
        || game.active_player().is_none_or(|active_player| active_player.id != player)
    {
        whys.push(actions::DeclarationWhy {
            creature: None,
            why: rules::Why::WrongTiming,
        });
    }
    let is_controlled_creature = |attacker: Entity| {
        answers.rules.entities.get(attacker).is_ok_and(|entity| {
            entity.get::<cards::Creature>().is_some()
                && entity
                    .get::<cards::Controller>()
                    .is_some_and(|controller| **controller == player)
        })
    };
    for attacker in attackers {
        if !is_controlled_creature(*attacker) {
            whys.push(actions::DeclarationWhy {
                creature: Some(*attacker),
                why: rules::Why::NotYours,
            });
        }
    }
    for attacker in attackers {
        match datalog::Solver::legality_or_illegal(
            answers,
            &events::Attack {
                attacker: *attacker,
                player,
            },
            player,
            &mut failures,
        ) {
            Some(rules::Legality::Illegal(reasons)) => {
                for why in reasons {
                    whys.push(actions::DeclarationWhy {
                        creature: Some(*attacker),
                        why,
                    });
                }
            }
            Some(rules::Legality::Legal) => {}
            None => {
                whys.push(actions::DeclarationWhy {
                    creature: Some(*attacker),
                    why: rules::Why::NotPerformable,
                });
            }
        }
    }
    for candidate in answers.rules.entities.iter() {
        if candidate.get::<cards::Creature>().is_some()
            && candidate.get::<cards::Controller>().is_some_and(|controller| **controller == player)
            && answers.rules.required_attack(candidate.id())
            && datalog::Solver::legality_or_illegal(
                answers,
                &events::Attack {
                    attacker: candidate.id(),
                    player,
                },
                player,
                &mut failures,
            ) == Some(rules::Legality::Legal)
            && !attackers.contains(&candidate.id())
        {
            whys.push(actions::DeclarationWhy {
                creature: Some(candidate.id()),
                why: rules::Why::Required,
            });
        }
    }
    let declaration = events::DeclareAttackers {
        attackers: attackers.to_vec(),
    };
    for why in rust::Evaluator::illegal_reasons(&answers.rules, &declaration, None) {
        if !whys.iter().any(|existing: &actions::DeclarationWhy| existing.why == why) {
            whys.push(actions::DeclarationWhy {
                creature: None,
                why,
            });
        }
    }
    if whys.is_empty() { Ok(()) } else { Err(whys) }
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::RESOLUTION_CAUSE;
    use crate::cards;
    use crate::datalog;
    use crate::events;
    use crate::players;
    use crate::rust;
    use bevy::ecs::system::RunSystemOnce;
    use magic_vocabulary::logic::event::Event;

    use crate::BATTLEFIELD;
    use crate::GameToBeDeleted;
    use crate::actions;
    use crate::declarations;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers, game: GameToBeDeleted| {
                assert_eq!(
                    declarations::Declarations::validate_attackers(
                        &answers,
                        &game,
                        p1.id,
                        &[*bears]
                    ),
                    Ok(())
                );
                assert_eq!(
                    declarations::Declarations::validate_attackers(&answers, &game, p2.id, &[]),
                    Err(vec![actions::DeclarationWhy {
                        creature: None,
                        why: rules::Why::WrongTiming,
                    }])
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn activate_602_5a_is_decided_by_the_cached_datalog_program() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST]).hand([LLANOWAR_ELVES]),
            P2.battlefield([WIND_DRAKE]),
        ]);
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [elf] = game.player(p1).cards_in(HAND).exactly::<1>(LLANOWAR_ELVES)?;
        game.play([
            p1.activate_ability(forest.ability()).cast(elf).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [elf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        assert!(game.has::<cards::SummoningSick>(elf));
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let ruleset = answers.rulesets.iter().next().unwrap();
            assert!(ruleset.revision > 0);
            let sick_with_tap = events::Activate {
                permanent: *elf,
                player: viewer,
                permanent_symbols: 1,
                ability: 0,
            };
            let sick_without_tap = events::Activate {
                permanent: *elf,
                player: viewer,
                permanent_symbols: 0,
                ability: 0,
            };
            assert_eq!(
                datalog::Solver::build_program(answers, &sick_with_tap).unwrap(),
                ruleset.program_for(*events::Activate::ID),
                "a compiled ruleset takes the cached Activate program"
            );
            let restriction = rules::Why::Restriction(events::activate::SUMMONING_SICK);
            assert_eq!(
                datalog::Solver::legality(answers, &sick_with_tap, viewer).unwrap(),
                Some(rules::Legality::Illegal(vec![restriction]))
            );
            assert_eq!(
                datalog::Solver::legality(answers, &sick_without_tap, viewer).unwrap(),
                Some(rules::Legality::Legal)
            );
            assert!(
                !rust::Evaluator::legal(&answers.rules, &sick_with_tap)
                    && rust::Evaluator::legal(&answers.rules, &sick_without_tap)
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn oracle_matches_for_a_move_that_cannot_enter_the_battlefield() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([GRIZZLY_BEARS, TEST_NO_TOKENS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let battlefield = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let graveyard = game.zone_entity(p1, GRAVEYARD).unwrap();
        game.pass_priority()?;
        let viewer = players::PlayerId(*p1);
        game.read_rules(|answers, _legal| {
            let entering = events::MoveToZone {
                exiled_by: None,
                object: *bears,
                to: battlefield,
                from: Some(battlefield),
                cause: RESOLUTION_CAUSE,
                counters: Vec::new(),
                is_entering_tapped: false,
                enters_face: None,
                library_position: None,
                then: None,
            };
            let burying = events::MoveToZone {
                to: graveyard,
                ..entering.clone()
            };
            let id = TEST_NO_TOKENS.restriction::<events::MoveToZone>().unwrap();
            assert_eq!(
                datalog::Solver::legality(answers, &entering, viewer).unwrap(),
                Some(rules::Legality::Illegal(vec![rules::Why::Restriction(id)]))
            );
            assert_eq!(
                datalog::Solver::legality(answers, &burying, viewer).unwrap(),
                Some(rules::Legality::Legal)
            );
            assert!(!rust::Evaluator::legal(&answers.rules, &entering));
            assert!(rust::Evaluator::legal(&answers.rules, &burying));
        })
        .unwrap();
        Ok(())
    }
}
