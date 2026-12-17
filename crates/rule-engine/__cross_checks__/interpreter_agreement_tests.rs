#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::RESOLUTION_CAUSE;
    use crate::cards;
    use crate::datalog;
    use crate::events;
    use crate::players;
    use crate::rules;
    use crate::rust;
    use crate::testing;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::LLANOWAR_ELVES;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TEST_NO_TOKENS;
    use crate::testing::TYPHOID_RATS;
    use crate::testing::TestResult;
    use crate::testing::WIND_DRAKE;
    use crate::turns;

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
                object: *bears,
                to: battlefield,
                from: Some(battlefield),
                cause: RESOLUTION_CAUSE,
                counters: Vec::new(),
                is_entering_tapped: false,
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
