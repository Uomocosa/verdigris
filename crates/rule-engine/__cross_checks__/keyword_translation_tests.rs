#[cfg(test)]
mod tests {
    use crate::datalog::assert_datalog::assert_datalog;
    use crate::datalog::relations::*;
    use frogmyr::Facts;
    use frogmyr::Program;
    use frogmyr::Scope;
    use frogmyr::Value;
    use frogmyr::traits::to_datalog::ToDatalog;
    use vocabulary::keywords::{defender, fear, flying, hexproof, indestructible, shadow, shroud};
    use vocabulary::logic::Event;
    use vocabulary::logic::KeywordRuleChange;
    use vocabulary::terms::Modification;

    use crate::BATTLEFIELD;
    use crate::datalog;
    use crate::datalog::bind_event_arguments;
    use crate::events;
    use crate::events::Attack;
    use crate::events::BecomeTarget;
    use crate::events::DeclareBlocker;
    use crate::events::Destroy;
    use crate::players;
    use crate::rules::prelude::*;
    use crate::testing::GIANT_SPIDER;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use crate::testing::WIND_DRAKE;
    use crate::turns;

    const HEXPROOF: &str = "702.11/hexproof";
    const INDESTRUCTIBLE: &str = "702.12/indestructible";
    const SHROUD: &str = "702.18/shroud";
    const SHADOW: &str = "702.28/shadow";
    const DEFENDER: &str = "702.3/defender";
    const FLYING: &str = "702.9/flying";
    const REACH: &str = "702.17/reach";
    const ON_BATTLEFIELD: &str = "on_battlefield";
    const CREATURE: &str = "Creature";
    const ARTIFACT: &str = "Artifact";
    const BLACK: &str = "Black";
    const FEAR: &str = "702.36/fear";

    #[test]
    fn hexproof_translation_matches_the_rule() {
        let expected = rules![
            violates(BecomeTarget::ID, X, Y, hexproof::CANT_BE_TARGETED)
                <- candidate(BecomeTarget::ID, X, Y), has_keyword(X, HEXPROOF),
                   !holds_0(X, Y), !controller(Y, X),
                   !waived(BecomeTarget::ID, X, Y, hexproof::CANT_BE_TARGETED);
            holds_0(X, Y) <- controller(X, W), controller(Y, W)
        ];
        assert_datalog!(keyword: hexproof().id, hexproof::hexproof().abilities(), expected);
    }

    #[test]
    fn indestructible_translation_matches_the_rule() {
        let expected = rules![
            violates(Destroy::ID, X, Y, indestructible::CANT_BE_DESTROYED)
                <- candidate(Destroy::ID, X, Y), has_keyword(X, INDESTRUCTIBLE),
                   !waived(Destroy::ID, X, Y, indestructible::CANT_BE_DESTROYED)
        ];
        assert_datalog!(
            keyword: indestructible().id,
            indestructible::indestructible().abilities(),
            expected
        );
    }

    #[test]
    fn shroud_translation_matches_the_rule() {
        let expected = rules![
            violates(BecomeTarget::ID, X, Y, shroud::CANT_BE_TARGETED)
                <- candidate(BecomeTarget::ID, X, Y), has_keyword(X, SHROUD),
                   !waived(BecomeTarget::ID, X, Y, shroud::CANT_BE_TARGETED)
        ];
        assert_datalog!(
            keyword: shroud().id,
            shroud::shroud().abilities(),
            expected
        );
    }

    #[test]
    fn shadow_translation_matches_the_rule() {
        let expected = rules![
            violates(DeclareBlocker::ID, X, Y, shadow::CANT_BE_BLOCKED_WITHOUT_SHADOW)
                <- candidate(DeclareBlocker::ID, X, Y), has_keyword(Y, SHADOW),
                   has(X, ON_BATTLEFIELD), card_type(X, CREATURE), !has_keyword(X, SHADOW),
                   !waived(DeclareBlocker::ID, X, Y, shadow::CANT_BE_BLOCKED_WITHOUT_SHADOW);
            violates(DeclareBlocker::ID, X, Y, shadow::CANT_BLOCK_WITHOUT_SHADOW)
                <- candidate(DeclareBlocker::ID, X, Y), has_keyword(X, SHADOW),
                   has(Y, ON_BATTLEFIELD), card_type(Y, CREATURE), !has_keyword(Y, SHADOW),
                   !waived(DeclareBlocker::ID, X, Y, shadow::CANT_BLOCK_WITHOUT_SHADOW)
        ];
        assert_datalog!(
            keyword: shadow().id,
            shadow::shadow().abilities(),
            expected
        );
    }

    #[test]
    fn defender_translation_matches_the_rule() {
        let expected = rules![
            violates(Attack::ID, X, Y, defender::CANT_ATTACK)
                <- candidate(Attack::ID, X, Y), has_keyword(X, DEFENDER),
                   !waived(Attack::ID, X, Y, defender::CANT_ATTACK)
        ];
        assert_datalog!(
            keyword: defender().id,
            defender::defender().abilities(),
            expected
        );
    }

    #[test]
    fn fear_translation_forbids_every_blocker_that_is_not_an_artifact_or_black_creature() {
        let expected = rules![
            violates(DeclareBlocker::ID, X, Y, fear::BLOCKERS)
                <- candidate(DeclareBlocker::ID, X, Y), has_keyword(Y, FEAR),
                   !has(X, ON_BATTLEFIELD),
                   !waived(DeclareBlocker::ID, X, Y, fear::BLOCKERS);
            violates(DeclareBlocker::ID, X, Y, fear::BLOCKERS)
                <- candidate(DeclareBlocker::ID, X, Y), has_keyword(Y, FEAR),
                   !card_type(X, CREATURE),
                   !waived(DeclareBlocker::ID, X, Y, fear::BLOCKERS);
            violates(DeclareBlocker::ID, X, Y, fear::BLOCKERS)
                <- candidate(DeclareBlocker::ID, X, Y), has_keyword(Y, FEAR),
                   !card_type(X, ARTIFACT), !color(X, BLACK),
                   !waived(DeclareBlocker::ID, X, Y, fear::BLOCKERS)
        ];
        assert_datalog!(keyword: fear().id, fear::fear().abilities(), expected);
    }

    #[test]
    fn flying_translation_matches_the_rule() {
        let expected = rules![
            violates(DeclareBlocker::ID, X, Y, flying::BLOCKERS)
                <- candidate(DeclareBlocker::ID, X, Y), has_keyword(Y, FLYING),
                   !has_keyword(X, FLYING), !has_keyword(X, REACH),
                   !waived(DeclareBlocker::ID, X, Y, flying::BLOCKERS);
            violates(DeclareBlocker::ID, X, Y, flying::BLOCKERS)
                <- candidate(DeclareBlocker::ID, X, Y), has_keyword(Y, FLYING),
                   !has(X, ON_BATTLEFIELD),
                   !waived(DeclareBlocker::ID, X, Y, flying::BLOCKERS);
            violates(DeclareBlocker::ID, X, Y, flying::BLOCKERS)
                <- candidate(DeclareBlocker::ID, X, Y), has_keyword(Y, FLYING),
                   !card_type(X, CREATURE),
                   !waived(DeclareBlocker::ID, X, Y, flying::BLOCKERS)
        ];
        assert_datalog!(keyword: flying().id, flying::flying().abilities(), expected);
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
                rules: std::iter::once(candidate).chain(translated).collect(),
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
