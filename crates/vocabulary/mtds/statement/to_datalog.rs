use crate::datalog;
use crate::logic;
use crate::terms;

use frogmyr::Atom;
use frogmyr::EngineError;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Scope;
use frogmyr::Term;
use frogmyr::Value;

const MAX_DISJUNCTS: usize = 16;

pub fn to_datalog(
    statement: &terms::Statement<logic::RestrictionId>,
    scope: &mut Scope,
) -> Result<Vec<Rule>, EngineError> {
    fn recursion(condition: &logic::Condition) -> Option<Vec<Vec<logic::Condition>>> {
        let condition = condition.distribute_of();
        let condition = match &condition {
            logic::Condition::Not(inner) => match inner.as_ref() {
                logic::Condition::Not(nested) => return recursion(nested),
                logic::Condition::All(children) => {
                    logic::Condition::Any(children.iter().map(|child| !child.clone()).collect())
                }
                logic::Condition::Any(children) => {
                    logic::Condition::All(children.iter().map(|child| !child.clone()).collect())
                }
                atom => return Some(vec![vec![!atom.clone()]]),
            },
            other => other.clone(),
        };
        match &condition {
            logic::Condition::Any(children) => {
                let mut disjuncts = Vec::new();
                for child in children {
                    disjuncts.extend(recursion(child)?);
                    if disjuncts.len() > MAX_DISJUNCTS {
                        return None;
                    }
                }
                Some(disjuncts)
            }
            logic::Condition::All(children) => {
                let mut combinations = vec![Vec::new()];
                for child in children {
                    let child_disjuncts = recursion(child)?;
                    let mut next = Vec::new();
                    for combination in &combinations {
                        for disjunct in &child_disjuncts {
                            let mut joined = combination.clone();
                            joined.extend(disjunct.iter().cloned());
                            next.push(joined);
                            if next.len() > MAX_DISJUNCTS {
                                return None;
                            }
                        }
                    }
                    combinations = next;
                }
                Some(combinations)
            }
            atom => Some(vec![vec![atom.clone()]]),
        }
    }

    let event = Term::Val(Value::Sym(scope.event()));
    let card = Term::Val(Value::from(statement.id));
    let subject = scope.subject();
    let player = scope.player();
    let head = Atom {
        rel: datalog::constants::VIOLATES,
        terms: vec![event, subject, player, card],
    };
    let candidate = Literal::Pos(Atom {
        rel: datalog::constants::CANDIDATE,
        terms: vec![event, subject, player],
    });
    let waived = Literal::Neg(Atom {
        rel: datalog::constants::WAIVED,
        terms: vec![event, subject, player, card],
    });
    let forbidden = !statement.condition.clone();
    let mut rules = Vec::new();
    if let Some(disjuncts) = recursion(&forbidden) {
        for conjunction in disjuncts {
            let mut body = vec![candidate.clone()];
            for term in conjunction {
                body.extend(term.to_datalog_as(scope, subject)?);
            }
            if !statement.unwaivable {
                body.push(waived.clone());
            }
            rules.push(Rule {
                head: head.clone(),
                body,
            });
        }
    } else {
        let holds = forbidden.to_datalog_holds(scope, subject)?;
        let mut body = vec![candidate, Literal::Pos(holds)];
        if !statement.unwaivable {
            body.push(waived);
        }
        rules.push(Rule { head, body });
    }
    rules.extend(scope.take_rules());
    Ok(rules)
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::datalog;
    use crate::datalog::constants::CANDIDATE;
    use crate::datalog::constants::VIOLATES;
    use crate::datalog::constants::WAIVED;
    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    use super::to_datalog;

    use frogmyr::Atom;
    use frogmyr::CmpOp;
    use frogmyr::Literal;
    use frogmyr::Rel;
    use frogmyr::Rule;
    use frogmyr::Scope;
    use frogmyr::Term;
    use frogmyr::Value;

    #[test]
    fn test_usage() {
        let restriction = logic::RestrictionId::rule("120.8/zero-damage")
            .restriction(!terms::ArgId("amount").is_amount(card_text::exactly(0)));
        let mut scope = Scope::new("120.3/deal-damage");
        let event = Term::Val(Value::Sym("120.3/deal-damage"));
        let card = Term::Val(Value::Sym("120.8/zero-damage"));
        assert_eq!(
            to_datalog(&restriction, &mut scope),
            Ok(vec![Rule {
                head: Atom {
                    rel: VIOLATES,
                    terms: vec![
                        event,
                        Term::Var(datalog::constants::X_VAR),
                        Term::Var(datalog::constants::Y_VAR),
                        card
                    ],
                },
                body: vec![
                    Literal::Pos(Atom {
                        rel: CANDIDATE,
                        terms: vec![
                            event,
                            Term::Var(datalog::constants::X_VAR),
                            Term::Var(datalog::constants::Y_VAR)
                        ],
                    }),
                    Literal::Pos(Atom {
                        rel: Rel("event_arg"),
                        terms: vec![Term::Val(Value::Sym("amount")), Term::Var("V0")],
                    }),
                    Literal::Cmp(Term::Var("V0"), CmpOp::Eq, Term::Val(Value::Int(0))),
                    Literal::Neg(Atom {
                        rel: WAIVED,
                        terms: vec![
                            event,
                            Term::Var(datalog::constants::X_VAR),
                            Term::Var(datalog::constants::Y_VAR),
                            card
                        ],
                    }),
                ],
            }])
        );
    }

    #[test]
    fn sorcery_timing_is_three_disjuncts() {
        let condition = !events::Cast::SPELL.is_a(terms::CardType::Instant)
            & !(card_text::main_phase()
                & card_text::stack_empty()
                & events::Cast::CASTER.is_active());
        let restriction = card_text::forbid(condition).citing(events::cast::SORCERY_TIMING);
        let mut scope = Scope::new(*events::Cast::ID);
        scope.bind(*events::Cast::SPELL, Term::Var(datalog::constants::X_VAR));
        scope.bind(*events::Cast::CASTER, Term::Var(datalog::constants::Y_VAR));
        let event = Term::Val(Value::Sym(*events::Cast::ID));
        let card = Term::Val(Value::from(events::cast::SORCERY_TIMING));
        let translated = to_datalog(&restriction, &mut scope).unwrap();
        assert_eq!(translated.len(), 3);
        let body = |condition: Vec<Literal>| {
            let mut body = vec![Literal::Pos(Atom {
                rel: CANDIDATE,
                terms: vec![event, scope.subject(), scope.player()],
            })];
            body.extend(condition);
            body.push(Literal::Neg(Atom {
                rel: WAIVED,
                terms: vec![event, scope.subject(), scope.player(), card],
            }));
            body
        };
        let negated = |rel: &'static str, terms: Vec<Term>| {
            Literal::Neg(Atom {
                rel: Rel(rel),
                terms,
            })
        };
        let not_instant = negated(
            "card_type",
            vec![
                Term::Var(datalog::constants::X_VAR),
                Term::Val(Value::Sym("Instant")),
            ],
        );
        assert_eq!(
            translated[0].body,
            body(vec![
                not_instant.clone(),
                negated("step", vec![Term::Val(Value::Sym("PrecombatMain"))]),
                negated("step", vec![Term::Val(Value::Sym("PostcombatMain"))]),
            ])
        );
        assert_eq!(
            translated[1].body,
            body(vec![
                not_instant.clone(),
                negated("stack_empty", vec![Term::Var(datalog::constants::Y_VAR)]),
            ])
        );
        assert_eq!(
            translated[2].body,
            body(vec![
                not_instant,
                negated("active", vec![Term::Var(datalog::constants::Y_VAR)])
            ])
        );
        for rule in &translated {
            assert_eq!(
                rule.head,
                Atom {
                    rel: VIOLATES,
                    terms: vec![
                        event,
                        Term::Var(datalog::constants::X_VAR),
                        Term::Var(datalog::constants::Y_VAR),
                        card
                    ],
                }
            );
        }
    }

    #[test]
    fn unwaivable_restrictions_have_no_waiver_literal() {
        let restriction = logic::RestrictionId::rule("305.3/not-own-turn")
            .restriction(!logic::Condition::from(card_text::card_type(
                terms::CardType::Land,
            )))
            .unwaivable();
        let mut scope = Scope::new("305.1/play");
        let rules = to_datalog(&restriction, &mut scope).unwrap();
        assert_eq!(rules.len(), 1);
        assert!(
            !rules[0].body.iter().any(|literal| matches!(
                literal,
                Literal::Neg(atom) if atom.rel == WAIVED
            )),
            "an unwaivable restriction cannot be waived: {:?}",
            rules[0]
        );
    }
}
