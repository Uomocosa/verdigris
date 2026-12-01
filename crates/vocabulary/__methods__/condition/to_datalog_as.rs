use frogmyr::Atom;
use frogmyr::EngineError;
use frogmyr::Literal;
use frogmyr::Rel;
use frogmyr::Rule;
use frogmyr::Scope;
use frogmyr::Term;
use frogmyr::Value;
use frogmyr::traits::to_datalog::ToDatalog;

use crate::datalog;
use crate::rules;

use super::unsupported;

pub fn to_datalog_as(
    condition: &rules::Condition,
    scope: &mut Scope,
    subject: Term,
) -> Result<Vec<Literal>, EngineError> {
    let unsupported = |what| Err::<Vec<Literal>, EngineError>(EngineError::Untranslatable { what });
    let positive = |relation: Rel, terms: Vec<Term>| {
        Literal::Pos(Atom {
            rel: relation,
            terms,
        })
    };
    match condition {
        rules::Condition::Has(component) => {
            let Some(symbol) = component.datalog_symbol() else {
                return unsupported("Condition::Has");
            };
            Ok(vec![positive(
                datalog::constants::HAS,
                vec![subject, Term::Val(Value::Sym(symbol))],
            )])
        }
        rules::Condition::HasKeyword(id) => Ok(vec![positive(
            datalog::constants::HAS_KEYWORD,
            vec![subject, Term::Val(Value::Sym(**id))],
        )]),
        rules::Condition::Of(reference, inner) => match reference {
            rules::ArgRef::Arg(id) => {
                let argument = scope.arg(**id);
                inner.to_datalog_as(scope, argument)
            }
            _ => unsupported("Condition::Of"),
        },
        rules::Condition::All(children) => {
            let mut literals = Vec::new();
            for child in children {
                literals.extend(child.to_datalog_as(scope, subject)?);
            }
            Ok(literals)
        }
        rules::Condition::Any(children) => {
            let head = Atom {
                rel: scope.fresh_holds(),
                terms: vec![scope.subject(), scope.player()],
            };
            for child in children {
                let child_head = child.to_datalog_holds(scope, subject)?;
                scope.push_rule(Rule {
                    head: head.clone(),
                    body: vec![Literal::Pos(child_head)],
                });
            }
            Ok(vec![Literal::Pos(head)])
        }
        rules::Condition::Not(inner) => match inner.as_ref() {
            rules::Condition::Not(nested) => nested.to_datalog_as(scope, subject),
            rules::Condition::ArgAmount(arg, comparison) => Ok(vec![Literal::Cmp(
                scope.arg(**arg),
                comparison.negated_cmp_op(),
                Term::Val(Value::Int(comparison.threshold())),
            )]),
            rules::Condition::Has(_)
            | rules::Condition::HasKeyword(_)
            | rules::Condition::Of(rules::ArgRef::Arg(_), _) => inner
                .to_datalog_as(scope, subject)?
                .into_iter()
                .map(|literal| match literal {
                    Literal::Pos(atom) => Ok(Literal::Neg(atom)),
                    Literal::Neg(atom) => Ok(Literal::Pos(atom)),
                    _ => Err(EngineError::Untranslatable {
                        what: "Condition::Not",
                    }),
                })
                .collect(),
            _other => {
                let child = inner.to_datalog_holds(scope, subject)?;
                Ok(vec![Literal::Neg(child)])
            }
        },
        rules::Condition::True => Ok(Vec::new()),
        rules::Condition::ArgAmount(arg, comparison) => Ok(vec![Literal::Cmp(
            scope.arg(**arg),
            comparison.to_datalog(scope)?,
            Term::Val(Value::Int(comparison.threshold())),
        )]),
        _other => unsupported::unsupported(condition),
    }
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::EngineError;
    use frogmyr::Literal;
    use frogmyr::Rel;
    use frogmyr::Rule;
    use frogmyr::Scope;
    use frogmyr::Term;
    use frogmyr::Value;
    use frogmyr::traits::to_datalog::ToDatalog;

    use crate::cards;
    use crate::events;
    use crate::keywords;
    use crate::rules;

    use super::to_datalog_as;

    #[test]
    fn test_usage() {
        let mut scope = Scope::new("508.1a/attack");
        let has = rules::has::<cards::Tapped>().of(events::Attack::ATTACKER);
        scope.bind(events::Attack::ATTACKER.0, Term::Var("C"));
        let subject = scope.subject();
        assert_eq!(
            to_datalog_as(&has, &mut scope, subject),
            Ok(vec![Literal::Pos(Atom {
                rel: Rel("has"),
                terms: vec![Term::Var("C"), Term::Val(Value::Sym("tapped"))],
            })])
        );
    }

    #[test]
    fn negated_component_and_of_flip_the_atom() {
        let mut scope = Scope::new("508.1a/attack");
        scope.bind(events::Attack::ATTACKER.0, Term::Var("C"));
        let subject = scope.subject();
        let negated = !rules::has::<cards::Creature>().of(events::Attack::ATTACKER);
        assert_eq!(
            to_datalog_as(&negated, &mut scope, subject),
            Ok(vec![Literal::Neg(Atom {
                rel: Rel("has"),
                terms: vec![Term::Var("C"), Term::Val(Value::Sym("creature"))],
            })])
        );
        let flying = keywords::KeywordId("702.9/flying");
        let keyword = rules::has_keyword(flying).of(events::Attack::ATTACKER);
        assert_eq!(
            to_datalog_as(&keyword, &mut scope, subject),
            Ok(vec![Literal::Pos(Atom {
                rel: Rel("has_keyword"),
                terms: vec![Term::Var("C"), Term::Val(Value::Sym(*flying))],
            })])
        );
    }

    #[test]
    fn all_concatenates_and_any_uses_a_fresh_holds_rule() {
        let mut scope = Scope::new("test/compounds");
        let subject = scope.subject();
        let both = rules::has::<cards::Creature>() & rules::has::<cards::Tapped>();
        let literals = to_datalog_as(&both, &mut scope, subject).unwrap();
        assert_eq!(literals.len(), 2);
        assert_eq!(scope.take_rules(), Vec::<Rule>::new());

        let either = rules::has::<cards::Creature>() | rules::has::<cards::Tapped>();
        let literals = to_datalog_as(&either, &mut scope, subject).unwrap();
        let rules = scope.take_rules();
        let head = |name| Atom {
            rel: Rel(name),
            terms: vec![Term::Var("C"), Term::Var("P")],
        };
        assert_eq!(literals, vec![Literal::Pos(head("holds_0"))]);
        assert_eq!(
            rules.len(),
            4,
            "one holds rule per disjunct plus one per child"
        );
        assert_eq!(
            rules[0],
            Rule {
                head: head("holds_1"),
                body: vec![Literal::Pos(Atom {
                    rel: Rel("has"),
                    terms: vec![Term::Var("C"), Term::Val(Value::Sym("creature"))],
                })],
            }
        );
        assert_eq!(rules[1].head, head("holds_0"));
        assert_eq!(rules[1].body, vec![Literal::Pos(head("holds_1"))]);
        assert_eq!(rules[3].head, head("holds_0"));
        assert_eq!(rules[3].body, vec![Literal::Pos(head("holds_2"))]);
    }

    #[test]
    fn negated_compound_negates_its_holds_atom() {
        let mut scope = Scope::new("test/negated-compound");
        let subject = scope.subject();
        let compound = rules::has::<cards::Creature>() & rules::has::<cards::Tapped>();
        let literals = to_datalog_as(&!compound, &mut scope, subject).unwrap();
        let rules = scope.take_rules();
        assert_eq!(rules.len(), 1);
        assert_eq!(
            literals,
            vec![Literal::Neg(rules[0].head.clone())],
            "the compound is wrapped in a holds atom, which is negated"
        );
    }

    #[test]
    fn unsupported_components_are_explicitly_untranslatable() {
        let mut scope = Scope::new("test/untranslatable");
        let subject = scope.subject();
        let condition = rules::has::<cards::Owner>();
        assert_eq!(
            to_datalog_as(&condition, &mut scope, subject),
            Err(EngineError::Untranslatable {
                what: "Condition::Has",
            })
        );
        let _ = ToDatalog::to_datalog(&condition, &mut scope);
    }
}
