use frogmyr::Atom;
use frogmyr::CmpOp;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;

use crate::datalog;
use crate::events;
use crate::rules;

pub fn translate_pick_owned_by(
    answers: &rules::Rules,
    set: rules::Players,
    context: events::AbilityContext,
) -> Result<Vec<Vec<Literal>>, datalog::TranslationError> {
    let you = match answers.resolve(rules::ArgRef::from(rules::YOU), &context) {
        Some(rules::ArgValue::Entity(found)) => found,
        Some(rules::ArgValue::Player(player)) => *player,
        Some(_) | None => {
            return Err(datalog::TranslationError::Untranslatable(
                rules::Condition::OwnedBy(set),
            ));
        }
    };
    let you = Term::Val(Value::Entity(you.to_bits()));
    let player = Literal::Pos(Atom {
        rel: datalog::Solver::PLAYER_FACT,
        terms: vec![Term::Var(datalog::Solver::X_VAR)],
    });
    let owned = Literal::Pos(Atom {
        rel: datalog::Solver::OWNER,
        terms: vec![Term::Var(datalog::Solver::X_VAR), Term::Var("W")],
    });
    let opposing = |subject: Term| {
        Literal::Pos(Atom {
            rel: datalog::Solver::OPPONENT,
            terms: vec![you, subject],
        })
    };
    match set {
        rules::Players::You => Ok(vec![
            vec![
                player,
                Literal::Cmp(Term::Var(datalog::Solver::X_VAR), CmpOp::Eq, you),
            ],
            vec![Literal::Pos(Atom {
                rel: datalog::Solver::OWNER,
                terms: vec![Term::Var(datalog::Solver::X_VAR), you],
            })],
        ]),
        rules::Players::Opponents | rules::Players::OtherThan(_) => Ok(vec![
            vec![player, opposing(Term::Var(datalog::Solver::X_VAR))],
            vec![owned, opposing(Term::Var("W"))],
        ]),
        rules::Players::All => Ok(vec![
            vec![player],
            vec![
                owned,
                Literal::Pos(Atom {
                    rel: datalog::Solver::PLAYER_FACT,
                    terms: vec![Term::Var("W")],
                }),
            ],
        ]),
    }
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use crate::datalog;
    use crate::events;
    use crate::rules;
    use crate::testing::*;

    use super::translate_pick_owned_by;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let context = events::AbilityContext {
            spell_or_ability: *p1,
        };
        game.read_rules(|answers, _| {
            assert_eq!(
                translate_pick_owned_by(&answers.rules, rules::Players::Opponents, context),
                Ok(vec![
                    vec![
                        Literal::Pos(Atom {
                            rel: datalog::Solver::PLAYER_FACT,
                            terms: vec![Term::Var(datalog::Solver::X_VAR)],
                        }),
                        Literal::Pos(Atom {
                            rel: datalog::Solver::OPPONENT,
                            terms: vec![
                                Term::Val(Value::Entity(p1.id.to_bits())),
                                Term::Var(datalog::Solver::X_VAR),
                            ],
                        }),
                    ],
                    vec![
                        Literal::Pos(Atom {
                            rel: datalog::Solver::OWNER,
                            terms: vec![Term::Var(datalog::Solver::X_VAR), Term::Var("W")],
                        }),
                        Literal::Pos(Atom {
                            rel: datalog::Solver::OPPONENT,
                            terms: vec![Term::Val(Value::Entity(p1.id.to_bits())), Term::Var("W"),],
                        }),
                    ],
                ]),
                "702.140a: owned by an opponent reads the owner fact"
            );
        })
        .unwrap();
    }
}
