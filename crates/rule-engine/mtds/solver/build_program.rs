use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Program;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;

use crate::datalog;
use crate::datalog::traits::datalog_event::DatalogEvent;
use crate::rules;

pub fn build_program<E: DatalogEvent>(
    answers: &datalog::Answers,
    event: &E,
) -> Result<Program, datalog::TranslationError> {
    let Some(candidate) =
        datalog::Solver::candidate_for::<E>().into_iter().next().map(|rule| rule.head)
    else {
        return Ok(Program { rules: Vec::new() });
    };
    let (card, holder) = (E::X.arg, E::Y.arg);
    let cached = answers
        .rulesets
        .iter()
        .next()
        .filter(|ruleset| ruleset.revision > 0)
        .map(|ruleset| ruleset.program_for(*E::ID));
    if let Some(program) = cached {
        return Ok(program);
    }
    let mut program_rules = datalog::Ruleset::base_rules::<E>();
    let mut next_hold = 0;
    let _known = datalog::Solver::registry_rules(
        &answers.rules,
        event,
        &candidate,
        &card,
        &holder,
        &mut program_rules,
        &mut next_hold,
    )?;
    datalog::Solver::card_restriction_rules(
        &answers.rules,
        &rules::ModificationsCache::new(&answers.rules),
        event,
        &candidate,
        &card,
        &holder,
        *E::ID,
        &mut program_rules,
        &mut next_hold,
    )?;
    program_rules.push(Rule {
        head: Atom {
            rel: datalog::Solver::VIOLATES,
            terms: vec![
                Term::Val(Value::Sym(*E::ID)),
                Term::Var(datalog::Solver::X_VAR),
                Term::Var(datalog::Solver::Y_VAR),
                Term::Var("I"),
            ],
        },
        body: vec![
            Literal::Pos(candidate),
            Literal::Pos(Atom {
                rel: datalog::Solver::ADDED,
                terms: vec![
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Var(datalog::Solver::Y_VAR),
                    Term::Var("I"),
                ],
            }),
            Literal::Neg(Atom {
                rel: datalog::Solver::WAIVED,
                terms: vec![
                    Term::Val(Value::Sym(*E::ID)),
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Var(datalog::Solver::Y_VAR),
                    Term::Var("I"),
                ],
            }),
        ],
    });
    Ok(Program {
        rules: program_rules,
    }
    .canonical())
}

#[cfg(test)]
mod tests {
    use crate::datalog::bind_event_arguments;
    use crate::testing::GIANT_SPIDER;
    use crate::testing::WIND_DRAKE;
    use crate::turns;
    use frogmyr::Facts;
    use frogmyr::Program;
    use frogmyr::Scope;
    use frogmyr::traits::to_datalog::ToDatalog;
    use std::collections::BTreeSet;
    use vocabulary::keywords::flying;
    use vocabulary::logic::KeywordRuleChange;
    use vocabulary::terms::Modification;

    use super::build_program;
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::datalog;
    use crate::events;
    use crate::players;
    use crate::rules;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TYPHOID_RATS;
    use crate::testing::TestCard;
    use crate::testing::TestResult;
    use frogmyr::Term;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST, GRIZZLY_BEARS]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.tick();
        game.read_rules(|answers, _legal| {
            let event = events::Play {
                card: *forest,
                player: players::PlayerId(*p1),
            };
            let program = build_program(answers, &event).unwrap();
            assert!(program.rules.iter().any(|rule| *rule.head.rel == "candidate"));
            assert_eq!(
                program.rules.iter().filter(|rule| *rule.head.rel == "violates").count(),
                9,
                "one violates rule per restriction plus the card-side veto"
            );
            assert_eq!(
                rules::Rules::base_restrictions::<events::Play>().len(),
                8,
                "Play gained a restriction; the program must cover it"
            );
            let viewer = players::PlayerId(*p1);
            let facts = datalog::Solver::project_facts(answers, viewer);
            let derived = program.evaluate(&facts).unwrap();
            let land_card = |card: &TestCard| {
                vec![
                    Value::Sym(*events::Play::ID),
                    Value::Entity(card.to_bits()),
                    Value::Entity(p1.to_bits()),
                    Value::Sym(events::play::NOT_A_LAND_CARD.card),
                ]
            };
            assert!(
                derived.contains(&datalog::Solver::VIOLATES, &land_card(&bears)),
                "a non-land card cannot be played as a land"
            );
            assert!(
                !derived.contains(&datalog::Solver::VIOLATES, &land_card(&forest)),
                "a land passes the LAND_CARD restriction"
            );
            let priority = vec![
                Value::Sym(*events::Play::ID),
                Value::Entity(forest.to_bits()),
                Value::Entity(p1.to_bits()),
                Value::Sym(events::play::NO_PRIORITY.card),
            ];
            assert!(
                !derived.contains(&datalog::Solver::VIOLATES, &priority),
                "the player with priority passes the PRIORITY restriction"
            );
        })
        .unwrap();
    }

    #[test]
    fn play_restrictions_match_the_hand_written_rules() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.read_rules(|answers, _legal| {
            let event = events::Play {
                card: *forest,
                player: players::PlayerId(*p1),
            };
            let program = build_program(answers, &event).unwrap();
            let mut written = BTreeSet::new();
            for rule in &program.rules {
                if *rule.head.rel != *datalog::Solver::VIOLATES {
                    continue;
                }
                if let [Term::Val(Value::Sym(play)), _, _, Term::Val(Value::Sym(id))] =
                    rule.head.terms.as_slice()
                    && *play == *events::Play::ID
                {
                    written.insert(*id);
                }
            }
            let expected: BTreeSet<&str> = BTreeSet::from([
                events::play::NO_PRIORITY.card,
                events::play::NOT_A_LAND_CARD.card,
                events::play::NOT_IN_HAND.card,
                events::play::NOT_MAIN_PHASE.card,
                events::play::STACK_NOT_EMPTY.card,
                events::play::NOT_OWNED.card,
                events::play::NOT_OWN_TURN.card,
                events::play::NO_LAND_PLAYS_LEFT.card,
            ]);
            assert_eq!(written, expected);
        })
        .unwrap();
    }

    #[test]
    fn building_the_program_twice_gives_equal_programs() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.read_rules(|answers, _legal| {
            let event = events::Play {
                card: *forest,
                player: players::PlayerId(*p1),
            };
            assert_eq!(
                build_program(answers, &event).unwrap(),
                build_program(answers, &event).unwrap()
            );
        })
        .unwrap();
    }
    #[test]
    fn test_usage_cast() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [spell] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.tick();
        game.read_rules(|answers, _legal| {
            let event = events::Cast {
                spell: *spell,
                caster: players::PlayerId(*p1),
            };
            let program = build_program(answers, &event).unwrap();
            assert_eq!(
                rules::Rules::base_restrictions::<events::Cast>().len(),
                7,
                "Cast has one SORCERY_TIMING restriction; the program must cover it"
            );
            assert!(program.rules.iter().any(|rule| *rule.head.rel == "candidate"));
            assert_eq!(
                program.rules.iter().filter(|rule| *rule.head.rel == "violates").count(),
                10,
                "one violates rule per restriction plus the card-side veto plus the two cast-in-form zone-permission rules (601.3e)"
            );
            let viewer = players::PlayerId(*p1);
            let facts = datalog::Solver::project_facts(answers, viewer);
            let derived = program.evaluate(&facts).unwrap();
            let not_a_land = vec![
                Value::Sym(*events::Cast::ID),
                Value::Entity(spell.to_bits()),
                Value::Entity(p1.to_bits()),
                Value::Sym(events::cast::NOT_A_LAND.card),
            ];
            assert!(
                derived.contains(&datalog::Solver::VIOLATES, &not_a_land),
                "a land cannot be cast as a spell"
            );
            let timing = vec![
                Value::Sym(*events::Cast::ID),
                Value::Entity(spell.to_bits()),
                Value::Entity(p1.to_bits()),
                Value::Sym(events::cast::SORCERY_TIMING.card),
            ];
            assert!(
                !derived.contains(&datalog::Solver::VIOLATES, &timing),
                "timing is about instants versus sorceries, not about lands"
            );
        })
        .unwrap();
    }

    #[test]
    fn cast_restrictions_match_the_hand_written_rules() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [spell] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.read_rules(|answers, _legal| {
            let event = events::Cast {
                spell: *spell,
                caster: players::PlayerId(*p1),
            };
            let program = build_program(answers, &event).unwrap();
            let mut written = BTreeSet::new();
            for rule in &program.rules {
                if *rule.head.rel != *datalog::Solver::VIOLATES {
                    continue;
                }
                if let [Term::Val(Value::Sym(cast)), _, _, Term::Val(Value::Sym(id))] =
                    rule.head.terms.as_slice()
                    && *cast == *events::Cast::ID
                {
                    written.insert(*id);
                }
            }
            let expected: BTreeSet<&str> = BTreeSet::from([
                events::cast::NO_PRIORITY.card,
                events::cast::NOT_IN_HAND.card,
                events::cast::NOT_OWNED.card,
                events::cast::NOT_A_LAND.card,
                events::cast::SORCERY_TIMING.card,
                "702.50a/cant-cast",
                "702.61a/split-second",
            ]);
            assert_eq!(written, expected);
        })
        .unwrap();
    }
    #[test]
    fn building_the_program_twice_gives_equal_programs_cast() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [spell] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.read_rules(|answers, _legal| {
            let event = events::Cast {
                spell: *spell,
                caster: players::PlayerId(*p1),
            };
            assert_eq!(
                build_program(answers, &event).unwrap(),
                build_program(answers, &event).unwrap()
            );
        })
        .unwrap();
    }
    #[test]
    fn test_usage_attack() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS, FOREST]), P2]);
        let [attacker] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [land] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST).unwrap();
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let event = events::Attack {
                attacker: *attacker,
                player: p1.id,
            };
            let program = build_program(answers, &event).unwrap();
            assert_eq!(
                rules::Rules::base_restrictions::<events::Attack>().len(),
                4,
                "Attack gained a restriction; the program must cover it"
            );
            assert!(program.rules.iter().any(|rule| *rule.head.rel == "candidate"));
            assert_eq!(
                program.rules.iter().filter(|rule| *rule.head.rel == "violates").count(),
                5,
                "one violates rule per restriction plus the card-side veto"
            );
            let viewer = players::PlayerId(*p1);
            let facts = datalog::Solver::project_facts(answers, viewer);
            let derived = program.evaluate(&facts).unwrap();
            let creature = vec![
                Value::Sym(*events::Attack::ID),
                Value::Entity(land.to_bits()),
                Value::Entity(p1.to_bits()),
                Value::Sym(events::attack::NOT_A_CREATURE.card),
            ];
            assert!(
                derived.contains(&datalog::Solver::VIOLATES, &creature),
                "a non-creature permanent cannot attack"
            );
            let bears_creature = vec![
                Value::Sym(*events::Attack::ID),
                Value::Entity(attacker.to_bits()),
                Value::Entity(p1.to_bits()),
                Value::Sym(events::attack::NOT_A_CREATURE.card),
            ];
            assert!(
                !derived.contains(&datalog::Solver::VIOLATES, &bears_creature),
                "a creature passes the CREATURE restriction"
            );
            let bears_untapped = vec![
                Value::Sym(*events::Attack::ID),
                Value::Entity(attacker.to_bits()),
                Value::Entity(p1.to_bits()),
                Value::Sym(events::attack::TAPPED.card),
            ];
            assert!(
                !derived.contains(&datalog::Solver::VIOLATES, &bears_untapped),
                "an untapped creature passes the UNTAPPED restriction"
            );
        })
        .unwrap();
        Ok(())
    }
    #[test]
    fn attack_restrictions_match_the_hand_written_rules() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [attacker] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.read_rules(|answers, _legal| {
            let event = events::Attack {
                attacker: *attacker,
                player: p1.id,
            };
            let program = build_program(answers, &event).unwrap();
            let mut written = BTreeSet::new();
            for rule in &program.rules {
                if *rule.head.rel != *datalog::Solver::VIOLATES {
                    continue;
                }
                if let [
                    Term::Val(Value::Sym(attack)),
                    _,
                    _,
                    Term::Val(Value::Sym(id)),
                ] = rule.head.terms.as_slice()
                    && *attack == *events::Attack::ID
                {
                    written.insert(*id);
                }
            }
            let expected: BTreeSet<&str> = BTreeSet::from([
                events::attack::NOT_A_CREATURE.card,
                events::attack::NOT_CONTROLLED.card,
                events::attack::TAPPED.card,
                events::attack::SUMMONING_SICK.card,
            ]);
            assert_eq!(written, expected);
        })
        .unwrap();
    }

    #[test]
    fn building_the_program_twice_gives_equal_programs_attack() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [attacker] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.read_rules(|answers, _legal| {
            let event = events::Attack {
                attacker: *attacker,
                player: p1.id,
            };
            assert_eq!(
                build_program(answers, &event).unwrap(),
                build_program(answers, &event).unwrap()
            );
        })
        .unwrap();
    }
    #[test]
    fn test_usage_declare_blocker() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield([GRIZZLY_BEARS, FOREST]).battlefield_tapped([TYPHOID_RATS]),
        ]);
        let [attacker] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [blocker] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [land] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [tapped] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let event = events::DeclareBlocker {
                blocker: *blocker,
                attacker: *attacker,
                player: p2.id,
            };
            let program = build_program(answers, &event).unwrap();
            assert_eq!(
                rules::Rules::base_restrictions::<events::DeclareBlocker>().len(),
                3,
                "DeclareBlocker gained a restriction; the program must cover it"
            );
            assert!(program.rules.iter().any(|rule| *rule.head.rel == "candidate"));
            assert_eq!(
                program.rules.iter().filter(|rule| *rule.head.rel == "violates").count(),
                4,
                "one violates rule per restriction plus the card-side veto"
            );
            let viewer = players::PlayerId(*p2);
            let facts = datalog::Solver::project_facts(answers, viewer);
            let derived = program.evaluate(&facts).unwrap();
            let creature = vec![
                Value::Sym(*events::DeclareBlocker::ID),
                Value::Entity(land.to_bits()),
                Value::Entity(attacker.to_bits()),
                Value::Sym(events::declare_blocker::NOT_A_CREATURE.card),
            ];
            assert!(
                derived.contains(&datalog::Solver::VIOLATES, &creature),
                "a non-creature permanent cannot block"
            );
            let bears_creature = vec![
                Value::Sym(*events::DeclareBlocker::ID),
                Value::Entity(blocker.to_bits()),
                Value::Entity(attacker.to_bits()),
                Value::Sym(events::declare_blocker::NOT_A_CREATURE.card),
            ];
            assert!(
                !derived.contains(&datalog::Solver::VIOLATES, &bears_creature),
                "a creature passes the CREATURE restriction"
            );
            let bears_untapped = vec![
                Value::Sym(*events::DeclareBlocker::ID),
                Value::Entity(blocker.to_bits()),
                Value::Entity(attacker.to_bits()),
                Value::Sym(events::declare_blocker::TAPPED.card),
            ];
            assert!(
                !derived.contains(&datalog::Solver::VIOLATES, &bears_untapped),
                "an untapped creature passes the UNTAPPED restriction"
            );
            let event = events::DeclareBlocker {
                blocker: *tapped,
                attacker: *attacker,
                player: p2.id,
            };
            let program = build_program(answers, &event).unwrap();
            let derived = program.evaluate(&facts).unwrap();
            let tapped_untapped = vec![
                Value::Sym(*events::DeclareBlocker::ID),
                Value::Entity(tapped.to_bits()),
                Value::Entity(attacker.to_bits()),
                Value::Sym(events::declare_blocker::TAPPED.card),
            ];
            assert!(
                derived.contains(&datalog::Solver::VIOLATES, &tapped_untapped),
                "a tapped creature cannot block"
            );
        })
        .unwrap();
        Ok(())
    }
    #[test]
    fn declare_blocker_restrictions_match_the_hand_written_rules() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [attacker] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [blocker] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.read_rules(|answers, _legal| {
            let event = events::DeclareBlocker {
                blocker: *blocker,
                attacker: *attacker,
                player: p2.id,
            };
            let program = build_program(answers, &event).unwrap();
            let mut written = BTreeSet::new();
            for rule in &program.rules {
                if *rule.head.rel != *datalog::Solver::VIOLATES {
                    continue;
                }
                if let [
                    Term::Val(Value::Sym(block)),
                    _,
                    _,
                    Term::Val(Value::Sym(id)),
                ] = rule.head.terms.as_slice()
                    && *block == *events::DeclareBlocker::ID
                {
                    written.insert(*id);
                }
            }
            let expected: BTreeSet<&str> = BTreeSet::from([
                events::declare_blocker::NOT_A_CREATURE.card,
                events::declare_blocker::NOT_CONTROLLED.card,
                events::declare_blocker::TAPPED.card,
            ]);
            assert_eq!(written, expected);
        })
        .unwrap();
    }

    #[test]
    fn building_the_program_twice_gives_equal_programs_declare_blocker() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [attacker] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [blocker] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.read_rules(|answers, _legal| {
            let event = events::DeclareBlocker {
                blocker: *blocker,
                attacker: *attacker,
                player: p2.id,
            };
            assert_eq!(
                build_program(answers, &event).unwrap(),
                build_program(answers, &event).unwrap()
            );
        })
        .unwrap();
    }

    #[test]
    fn discard_restrictions_match_the_hand_written_rules() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.read_rules(|answers, _legal| {
            let event = events::Discard {
                cards: vec![*forest],
                cause: rules::EventId("608.2/resolve"),
            };
            let program = build_program(answers, &event).unwrap();
            assert!(program.rules.iter().any(|rule| *rule.head.rel == "candidate"));
            let mut written = BTreeSet::new();
            for rule in &program.rules {
                if *rule.head.rel != *datalog::Solver::VIOLATES {
                    continue;
                }
                if let [
                    Term::Val(Value::Sym(discarding)),
                    _,
                    _,
                    Term::Val(Value::Sym(id)),
                ] = rule.head.terms.as_slice()
                    && *discarding == *events::Discard::ID
                {
                    written.insert(*id);
                }
            }
            let expected: BTreeSet<&str> = BTreeSet::new();
            assert_eq!(
                written, expected,
                "Discard has no base restrictions, only card-side vetoes"
            );
        })
        .unwrap();
    }

    #[test]
    fn become_target_restrictions_match_the_hand_written_rules() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.read_rules(|answers, _legal| {
            let event = events::BecomeTarget {
                target: vocabulary::terms::ObjectOrPlayer::Object(*forest),
                targeted_by: *forest,
            };
            let program = build_program(answers, &event).unwrap();
            assert!(program.rules.iter().any(|rule| *rule.head.rel == "candidate"));
            let mut written = BTreeSet::new();
            for rule in &program.rules {
                if *rule.head.rel != *datalog::Solver::VIOLATES {
                    continue;
                }
                if let [
                    Term::Val(Value::Sym(targeting)),
                    _,
                    _,
                    Term::Val(Value::Sym(id)),
                ] = rule.head.terms.as_slice()
                    && *targeting == *events::BecomeTarget::ID
                {
                    written.insert(*id);
                }
            }
            let expected: BTreeSet<&str> = BTreeSet::new();
            assert_eq!(
                written, expected,
                "BecomeTarget has no base restrictions, only card-side vetoes"
            );
        })
        .unwrap();
    }

    #[test]
    fn flying_translation_verdicts_match_the_production_rule() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WIND_DRAKE]),
            P2.battlefield([GRIZZLY_BEARS, GIANT_SPIDER]),
        ]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [spider] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GIANT_SPIDER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([drake]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p2);
            let facts = datalog::Solver::project_facts(answers, viewer);
            let mut scope = Scope::new(*events::DeclareBlocker::ID);
            bind_event_arguments::bind_event_arguments(*events::DeclareBlocker::ID, &mut scope);
            let translated: Vec<frogmyr::Rule> = flying::flying()
                .abilities()
                .into_iter()
                .flat_map(|modification| {
                    let Modification::Rule(change) = modification else {
                        panic!("flying is a rule change");
                    };
                    let keyed = KeywordRuleChange::new(flying().id, change);
                    ToDatalog::to_datalog(&keyed, &mut scope).unwrap()
                })
                .collect();
            let candidate = datalog::Solver::candidate_for::<events::DeclareBlocker>();
            let new_program = Program {
                rules: candidate.into_iter().chain(translated).collect(),
            };
            let verdicts_for = |program: &Program, blocker| {
                let event = events::DeclareBlocker {
                    blocker,
                    attacker: *drake,
                    player: viewer,
                };
                let old_program = datalog::Solver::build_program(answers, &event).unwrap();
                [&old_program, program]
                    .into_iter()
                    .map(|candidate_program| {
                        let derived: Facts = candidate_program.evaluate(&facts).unwrap();
                        derived
                            .iter()
                            .filter(|(rel, tuple)| {
                                *rel == datalog::Solver::VIOLATES
                                    && tuple.last() == Some(&Value::from(flying::BLOCKERS))
                            })
                            .map(|(_, tuple)| tuple[1])
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>()
            };
            let mut observed = Vec::new();
            for blocker in [*bears, *spider] {
                let verdicts = verdicts_for(&new_program, blocker);
                assert_eq!(verdicts[0], verdicts[1], "new and old verdicts must agree");
                observed.push((
                    blocker,
                    verdicts[1].contains(&Value::Entity(blocker.to_bits())),
                ));
            }
            assert_eq!(
                observed,
                vec![(*bears, true), (*spider, false)],
                "a non-flyer cannot block a flyer; reach can"
            );
        })
        .unwrap();
        Ok(())
    }
}
