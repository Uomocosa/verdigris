use crate::logic;
use crate::terms;

use crate::datalog;

use frogmyr::Atom;
use frogmyr::EngineError;
use frogmyr::Literal;
use frogmyr::Scope;
use frogmyr::Term;
use frogmyr::Value;

pub fn not_to_datalog(
    inner: &logic::Condition,
    scope: &mut Scope,
    subject: Term,
) -> Result<Vec<Literal>, EngineError> {
    let unsupported = |what| Err(EngineError::Untranslatable { what });
    let negative = |literals: Vec<Literal>| {
        literals
            .into_iter()
            .map(|literal| match literal {
                Literal::Pos(atom) => Ok(Literal::Neg(atom)),
                Literal::Neg(atom) => Ok(Literal::Pos(atom)),
                _ => unsupported("Condition::Not"),
            })
            .collect()
    };
    match inner {
        logic::Condition::Not(nested) => nested.to_datalog_as(scope, subject),
        logic::Condition::ArgAmount(arg, comparison) => {
            let Some(threshold) = comparison.fixed() else {
                return inner.unsupported();
            };
            let value = scope.arg(**arg);
            Ok(vec![
                Literal::Pos(Atom {
                    rel: datalog::constants::EVENT_ARG,
                    terms: vec![Term::Val(Value::Sym(**arg)), value],
                }),
                Literal::Cmp(
                    value,
                    comparison.negated_cmp_op(),
                    Term::Val(Value::Int(i64::from(threshold))),
                ),
            ])
        }
        logic::Condition::Any(children) => {
            let mut literals = Vec::new();
            for child in children {
                literals.extend((!child.clone()).to_datalog_as(scope, subject)?);
            }
            Ok(literals)
        }
        _ => {
            if let Some(atoms) = inner.supported(scope, subject)
                && atoms.len() == 1
            {
                return negative(atoms);
            }
            match inner {
                logic::Condition::Has(_)
                | logic::Condition::HasKeyword(_)
                | logic::Condition::Of(terms::ArgRef::Arg(_), _) => {
                    let literals = inner.to_datalog_as(scope, subject)?;
                    if literals.len() == 1 {
                        return negative(literals);
                    }
                    Ok(vec![Literal::Neg(inner.to_datalog_holds(scope, subject)?)])
                }
                _ => Ok(vec![Literal::Neg(inner.to_datalog_holds(scope, subject)?)]),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::datalog;
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::not_to_datalog;

    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Rel;
    use frogmyr::Scope;
    use frogmyr::Term;
    use frogmyr::Value;

    #[test]
    fn test_usage() {
        let mut scope = Scope::new("305.1/play");
        scope.bind(*events::Play::PLAYER, Term::Var(datalog::constants::Y_VAR));
        let subject = scope.subject();
        let negated = not_to_datalog(
            &card_text::has_priority(events::Play::PLAYER),
            &mut scope,
            subject,
        )
        .unwrap();
        assert_eq!(
            negated,
            vec![Literal::Neg(Atom {
                rel: Rel("priority"),
                terms: vec![Term::Var(datalog::constants::Y_VAR)],
            })]
        );
    }

    #[test]
    fn negated_main_phase_is_two_step_literals() {
        let mut scope = Scope::new("305.1/play");
        let subject = scope.subject();
        let negated = not_to_datalog(&card_text::main_phase(), &mut scope, subject).unwrap();
        let step = |name: &'static str| {
            Literal::Neg(Atom {
                rel: Rel("step"),
                terms: vec![Term::Val(Value::Sym(name))],
            })
        };
        assert_eq!(negated, vec![step("PrecombatMain"), step("PostcombatMain")]);
        assert_eq!(scope.take_rules(), Vec::<frogmyr::Rule>::new());
        let double = not_to_datalog(
            &logic::Condition::Not(Box::new(logic::Condition::from(card_text::card_type(
                terms::CardType::Land,
            )))),
            &mut scope,
            subject,
        )
        .unwrap();
        assert_eq!(
            double,
            vec![Literal::Pos(Atom {
                rel: Rel("card_type"),
                terms: vec![
                    Term::Var(datalog::constants::X_VAR),
                    Term::Val(Value::Sym("Land"))
                ],
            })]
        );
    }

    #[test]
    fn negated_compound_still_uses_a_helper_rule() {
        let mut scope = Scope::new("test/negated-compound");
        let subject = scope.subject();
        let compound = card_text::has::<terms::Creature>() & card_text::has::<terms::Tapped>();
        let literals = not_to_datalog(&compound, &mut scope, subject).unwrap();
        let rules = scope.take_rules();
        assert_eq!(rules.len(), 1);
        assert_eq!(literals, vec![Literal::Neg(rules[0].head.clone())]);
    }
}
