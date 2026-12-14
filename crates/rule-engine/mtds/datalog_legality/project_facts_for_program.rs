use std::collections::BTreeSet;

use frogmyr::Facts;
use frogmyr::Program;
use frogmyr::Rel;

use crate::legality;
use crate::players;
use crate::rules;

pub fn project_facts_for_program(
    answers: &rules::Rules,
    viewer: players::PlayerId,
    program: &Program,
) -> Result<Facts, legality::TranslationError> {
    use crate::legality::DatalogLegality as L;

    let produced: BTreeSet<Rel> =
        L::PROJECTORS.iter().flat_map(|projector| projector.produces.iter().copied()).collect();
    let needed: BTreeSet<Rel> =
        program.input_relations().intersection(&produced).copied().collect();
    L::project_facts_for(answers, viewer, &needed)
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Program;
    use frogmyr::Rel;
    use frogmyr::Rule;
    use frogmyr::Term;
    use frogmyr::Value;

    use crate::HAND;
    use crate::legality;
    use crate::players;
    use crate::testing::FOREST;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;

    use super::project_facts_for_program;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let card_type = legality::DatalogLegality::CARD_TYPE;
            let program = Program {
                rules: vec![
                    Rule {
                        head: Atom {
                            rel: card_type,
                            terms: vec![Term::Var("E"), Term::Var("T")],
                        },
                        body: vec![Literal::Pos(Atom {
                            rel: legality::DatalogLegality::OBJECT,
                            terms: vec![Term::Var("E")],
                        })],
                    },
                    Rule {
                        head: Atom {
                            rel: Rel("seen"),
                            terms: vec![Term::Var("E"), Term::Var("T")],
                        },
                        body: vec![Literal::Pos(Atom {
                            rel: card_type,
                            terms: vec![Term::Var("E"), Term::Var("T")],
                        })],
                    },
                ],
            };
            let facts =
                project_facts_for_program(answers, players::PlayerId(*p1), &program).unwrap();
            assert!(facts.contains(
                &legality::DatalogLegality::OBJECT,
                &[Value::Entity(forest.to_bits())]
            ));
            assert!(facts.contains(
                &card_type,
                &[Value::Entity(forest.to_bits()), Value::Sym("Land")]
            ));
            assert!(!facts.contains(
                &legality::DatalogLegality::PLAYER_FACT,
                &[Value::Entity(players::PlayerId(*p1).to_bits())]
            ));
        })
        .unwrap();
        Ok(())
    }
}
