use frogmyr::Atom;
use frogmyr::CmpOp;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;

use crate::events;
use crate::legality;
use crate::rules;

pub fn translate_pick_controlled_by(
    answers: &rules::Rules,
    set: rules::Players,
    context: events::AbilityContext,
) -> Result<Vec<Vec<Literal>>, legality::TranslationError> {
    let you = match answers.resolve(rules::YOU, &context) {
        Some(rules::ArgValue::Entity(found)) => found,
        Some(rules::ArgValue::Player(player)) => *player,
        Some(_) | None => {
            return Err(legality::TranslationError::Untranslatable(
                rules::Condition::ControlledBy(set),
            ));
        }
    };
    let you = Term::Val(Value::Entity(you.to_bits()));
    let player = Literal::Pos(Atom {
        rel: legality::DatalogLegality::PLAYER_FACT,
        terms: vec![Term::Var("C")],
    });
    let controlled = Literal::Pos(Atom {
        rel: legality::DatalogLegality::CONTROLLER,
        terms: vec![Term::Var("C"), Term::Var("W")],
    });
    let opposing = |subject: Term| {
        Literal::Pos(Atom {
            rel: legality::DatalogLegality::OPPONENT,
            terms: vec![you, subject],
        })
    };
    match set {
        rules::Players::You => Ok(vec![
            vec![player, Literal::Cmp(Term::Var("C"), CmpOp::Eq, you)],
            vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::CONTROLLER,
                terms: vec![Term::Var("C"), you],
            })],
        ]),
        rules::Players::Opponents => Ok(vec![
            vec![player, opposing(Term::Var("C"))],
            vec![controlled, opposing(Term::Var("W"))],
        ]),
        rules::Players::All => Ok(vec![
            vec![player],
            vec![
                controlled,
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::PLAYER_FACT,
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

    use crate::events;
    use crate::legality;
    use crate::rules;
    use crate::testing::*;

    use super::translate_pick_controlled_by;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let context = events::AbilityContext {
            spell_or_ability: *p1,
        };
        game.read_rules(|answers, _| {
            assert_eq!(
                translate_pick_controlled_by(answers, rules::Players::Opponents, context),
                Ok(vec![
                    vec![
                        Literal::Pos(Atom {
                            rel: legality::DatalogLegality::PLAYER_FACT,
                            terms: vec![Term::Var("C")],
                        }),
                        Literal::Pos(Atom {
                            rel: legality::DatalogLegality::OPPONENT,
                            terms: vec![Term::Val(Value::Entity(p1.id.to_bits())), Term::Var("C"),],
                        }),
                    ],
                    vec![
                        Literal::Pos(Atom {
                            rel: legality::DatalogLegality::CONTROLLER,
                            terms: vec![Term::Var("C"), Term::Var("W")],
                        }),
                        Literal::Pos(Atom {
                            rel: legality::DatalogLegality::OPPONENT,
                            terms: vec![Term::Val(Value::Entity(p1.id.to_bits())), Term::Var("W"),],
                        }),
                    ],
                ])
            );
        })
        .unwrap();
    }
}
