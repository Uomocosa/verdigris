use crate::THIS;
use crate::effects;
use crate::events;
use crate::keywords;
use crate::rules;

/// 702.9b A creature with flying can’t be blocked except by creatures with flying and/or reach. A
/// creature with flying can block a creature with or without flying. (See rule 509, “Declare
/// Blockers Step,” and rule 702.17, “Reach.”)
#[must_use]
pub fn r702_9b_flying() -> keywords::Keyword {
    keywords::Keyword::from_plain(ID, abilities)
}

pub const ID: keywords::KeywordId = keywords::KeywordId("702.9/flying");
pub const BLOCKERS: rules::RestrictionId = rules::RestrictionId::rule("702.9b/blockers");

fn abilities() -> Vec<effects::Modification> {
    vec![
        THIS.as_::<events::DeclareBlocker>(events::DeclareBlocker::ATTACKER)
            .forbid(
                !(events::DeclareBlocker::BLOCKER.has(keywords::flying::ID)
                    | events::DeclareBlocker::BLOCKER.has(keywords::reach::ID)),
            )
            .citing(BLOCKERS),
    ]
}

#[cfg(test)]
mod tests {
    use frogmyr::Facts;
    use frogmyr::Program;
    use frogmyr::Scope;
    use frogmyr::Value;
    use frogmyr::traits::to_datalog::ToDatalog;
    use vocabulary::rules::traits::event::Event;

    use crate::BATTLEFIELD;
    use crate::effects;
    use crate::events;
    use crate::keywords;
    use crate::legality;
    use crate::legality::prelude::*;
    use crate::players;
    use crate::testing::GIANT_SPIDER;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use crate::testing::WIND_DRAKE;
    use crate::turns;

    use super::BLOCKERS;
    use super::ID;

    const FLYING: &str = "702.9/flying";
    const REACH: &str = "702.17/reach";

    #[test]
    fn test_usage() {
        assert_eq!(super::r702_9b_flying().id, ID);
        assert_eq!(super::r702_9b_flying().abilities(), super::abilities());
        assert_eq!(
            super::abilities(),
            vec![effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::event::<events::DeclareBlocker>(),
                change: rules::Change::Restrict {
                    holder: events::DeclareBlocker::ATTACKER.into(),
                    restriction: BLOCKERS.restriction(
                        !(!(events::DeclareBlocker::BLOCKER.has(keywords::flying::ID)
                            | events::DeclareBlocker::BLOCKER.has(keywords::reach::ID)))
                    ),
                },
            })]
        );
    }

    #[test]
    fn translation_matches_the_rule() {
        let datalog_rules = rules![
            violates(DeclareBlocker::ID, C, P, BLOCKERS)
                <- candidate(DeclareBlocker::ID, C, P), has_keyword(P, FLYING),
                   !has_keyword(C, FLYING), !has_keyword(C, REACH),
                   !waived(DeclareBlocker::ID, C, P, BLOCKERS)
        ];
        assert_datalog!(keyword: ID, super::abilities(), datalog_rules);
    }

    #[test]
    fn translation_verdicts_match_the_production_rule() -> TestResult {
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
            let facts = legality::DatalogLegality::project_facts(answers, viewer);
            let mut scope = Scope::new(*events::DeclareBlocker::ID);
            crate::legality::bind_event_arguments::bind_event_arguments(
                *events::DeclareBlocker::ID,
                &mut scope,
            );
            let translated: Vec<frogmyr::Rule> = super::abilities()
                .into_iter()
                .flat_map(|modification| {
                    let effects::Modification::Rule(change) = modification else {
                        panic!("flying is a rule change");
                    };
                    let keyed = vocabulary::rules::KeywordRuleChange::new(ID, change);
                    ToDatalog::to_datalog(&keyed, &mut scope).unwrap()
                })
                .collect();
            let candidate = legality::DatalogLegality::candidate_for::<events::DeclareBlocker>();
            let new_program = Program {
                rules: std::iter::once(candidate).chain(translated).collect(),
            };
            let verdicts_for = |program: &Program, blocker| {
                let event = events::DeclareBlocker {
                    blocker,
                    attacker: *drake,
                    player: viewer,
                };
                let old_program =
                    legality::DatalogLegality::build_program(answers, &event).unwrap();
                [&old_program, program]
                    .into_iter()
                    .map(|candidate_program| {
                        let derived: Facts = candidate_program.evaluate(&facts).unwrap();
                        derived
                            .iter()
                            .filter(|(rel, tuple)| {
                                *rel == legality::DatalogLegality::VIOLATES
                                    && tuple.last() == Some(&Value::from(BLOCKERS))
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
