use crate::datalog;
use crate::events;
use crate::rules;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;

pub fn grounded_holder(
    answers: &rules::Rules,
    reference: rules::ArgRef,
    inner: &rules::Condition,
    context: events::AbilityContext,
) -> Result<Vec<Literal>, datalog::TranslationError> {
    let untranslatable = || {
        datalog::TranslationError::Untranslatable(rules::Condition::Of(
            reference,
            Box::new(inner.clone()),
        ))
    };
    let holder = match answers.resolve(reference, &context) {
        Some(rules::ArgValue::Entity(found)) => found,
        Some(rules::ArgValue::ObjectOrPlayer(found)) => found.entity(),
        Some(rules::ArgValue::Player(player)) => *player,
        _ => return Err(untranslatable()),
    };
    let holder_term = Term::Val(Value::Entity(holder.to_bits()));
    let replace_subject = |term: Term| {
        if term == Term::Var(datalog::X_VAR) || term == Term::Var(datalog::Y_VAR) {
            holder_term
        } else {
            term
        }
    };
    let replace_atom = |atom: Atom| Atom {
        rel: atom.rel,
        terms: atom.terms.into_iter().map(replace_subject).collect(),
    };
    let Some(literals) = datalog::Solver::translate_subject_condition(inner, Some(reference), "X")?
    else {
        return Err(untranslatable());
    };
    let grounded: Vec<Literal> = literals
        .into_iter()
        .map(|literal| match literal {
            Literal::Pos(atom) => Literal::Pos(replace_atom(atom)),
            Literal::Neg(atom) => Literal::Neg(replace_atom(atom)),
            Literal::Cmp(left, op, right) => {
                Literal::Cmp(replace_subject(left), op, replace_subject(right))
            }
            Literal::Count { output, body } => Literal::Count {
                output,
                body: body.into_iter().map(replace_atom).collect(),
            },
        })
        .collect();
    let y_is_grounded = grounded.iter().all(|literal| match literal {
        Literal::Pos(atom) | Literal::Neg(atom) => {
            atom.terms.iter().all(|term| term != &Term::Var(datalog::Y_VAR))
        }
        Literal::Cmp(left, _, right) => {
            left != &Term::Var(datalog::Y_VAR) && right != &Term::Var(datalog::Y_VAR)
        }
        Literal::Count { body, .. } => {
            body.iter().all(|atom| atom.terms.iter().all(|term| term != &Term::Var(datalog::Y_VAR)))
        }
    });
    if y_is_grounded {
        Ok(grounded)
    } else {
        Err(untranslatable())
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::cards;
    use crate::datalog;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use frogmyr::Atom;
    use frogmyr::CmpOp;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use super::grounded_holder;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let context = events::AbilityContext {
            spell_or_ability: *bears,
        };
        game.read_rules(|answers, _| {
            assert_eq!(
                grounded_holder(
                    &answers.rules,
                    magic_vocabulary::THIS.into(),
                    &rules::Condition::from(magic_vocabulary::card_text::color(
                        cards::Color::Green
                    )),
                    context,
                ),
                Ok(vec![Literal::Pos(Atom {
                    rel: datalog::Solver::CONSIDERED_COLOR,
                    terms: vec![
                        Term::Val(Value::Entity((*bears).to_bits())),
                        Term::Val(Value::Sym(datalog::Solver::color_name(cards::Color::Green))),
                    ],
                })])
            );
        })
        .unwrap();
    }

    #[test]
    fn relative_characteristic_grounds_y_to_the_holder() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let context = events::AbilityContext {
            spell_or_ability: *bears,
        };
        let holder = Term::Val(Value::Entity((*bears).to_bits()));
        game.read_rules(|answers, _| {
            assert_eq!(
                grounded_holder(
                    &answers.rules,
                    magic_vocabulary::THIS.into(),
                    &rules::power().is(rules::greater_than(
                        rules::power().of(magic_vocabulary::THIS)
                    )),
                    context,
                ),
                Ok(vec![
                    Literal::Pos(Atom {
                        rel: datalog::Solver::CONSIDERED_CHARACTERISTIC,
                        terms: vec![holder, Term::Val(Value::Sym("Power")), Term::Var("N"),],
                    }),
                    Literal::Pos(Atom {
                        rel: datalog::Solver::CHARACTERISTIC,
                        terms: vec![holder, Term::Val(Value::Sym("Power")), Term::Var("M"),],
                    }),
                    Literal::Cmp(Term::Var("N"), CmpOp::Gt, Term::Var("M")),
                ])
            );
        })
        .unwrap();
    }
}
