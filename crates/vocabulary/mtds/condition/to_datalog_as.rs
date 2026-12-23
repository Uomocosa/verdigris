use crate::datalog;
use crate::logic;
use crate::terms;

use frogmyr::Atom;
use frogmyr::EngineError;
use frogmyr::Literal;
use frogmyr::Rel;
use frogmyr::Rule;
use frogmyr::Scope;
use frogmyr::Term;
use frogmyr::Value;
use frogmyr::traits::to_datalog::ToDatalog;

pub fn to_datalog_as(
    condition: &logic::Condition,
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
    if let Some(atoms) = condition.supported(scope, subject) {
        return Ok(atoms);
    }
    match condition {
        logic::Condition::Has(component) => {
            let Some(symbol) = component.datalog_symbol() else {
                return unsupported("Condition::Has");
            };
            Ok(vec![positive(
                datalog::constants::HAS,
                vec![subject, Term::Val(Value::Sym(symbol))],
            )])
        }
        logic::Condition::HasKeyword(id) => Ok(vec![positive(
            datalog::constants::HAS_KEYWORD,
            vec![subject, Term::Val(Value::Sym(**id))],
        )]),
        logic::Condition::HasDesignation(designation) => Ok(vec![positive(
            datalog::constants::HAS_DESIGNATION,
            vec![subject, Term::Val(Value::Sym(designation.0))],
        )]),
        logic::Condition::NameIs(name) => Ok(vec![positive(
            datalog::constants::NAME,
            vec![
                subject,
                Term::Val(Value::Sym(datalog::Symbols::interned_name(name.as_str()))),
            ],
        )]),
        logic::Condition::Of(reference, inner) => match reference {
            terms::ArgRef::Arg(id) => {
                let argument = scope.arg(**id);
                inner.to_datalog_as(scope, argument)
            }
            _ => unsupported("Condition::Of"),
        },
        logic::Condition::All(children) => {
            let mut literals = Vec::new();
            for child in children {
                literals.extend(child.to_datalog_as(scope, subject)?);
            }
            Ok(literals)
        }
        logic::Condition::Any(children) => {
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
        logic::Condition::PointsTo(component, terms::ArgRef::DefendingPlayerOf(attacker))
            if *component == logic::ComponentRef::relation::<terms::Controller>() =>
        {
            let attacker = scope.arg(**attacker);
            let defending = scope.fresh_var();
            Ok(vec![
                positive(
                    datalog::constants::ATTACKING_PLAYER,
                    vec![attacker, defending],
                ),
                positive(datalog::constants::CONTROLLER, vec![subject, defending]),
            ])
        }
        logic::Condition::CountOf(..) => condition.count_to_datalog(scope, subject),
        logic::Condition::Not(inner) => inner.not_to_datalog(scope, subject),
        logic::Condition::True => Ok(Vec::new()),
        logic::Condition::ArgAmount(arg, comparison) => {
            let Some(threshold) = comparison.fixed() else {
                return condition.unsupported();
            };
            let value = scope.arg(**arg);
            Ok(vec![
                positive(
                    datalog::constants::EVENT_ARG,
                    vec![Term::Val(Value::Sym(**arg)), value],
                ),
                Literal::Cmp(
                    value,
                    comparison.to_datalog(scope)?,
                    Term::Val(Value::Int(i64::from(threshold))),
                ),
            ])
        }
        _other => condition.unsupported(),
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::datalog;
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::to_datalog_as;

    use frogmyr::Atom;
    use frogmyr::EngineError;
    use frogmyr::Literal;
    use frogmyr::Rel;
    use frogmyr::Rule;
    use frogmyr::Scope;
    use frogmyr::Term;
    use frogmyr::Value;
    use frogmyr::traits::to_datalog::ToDatalog;

    #[test]
    fn test_usage() {
        let mut scope = Scope::new("508.1a/attack");
        let has = card_text::has::<terms::Tapped>().of(events::Attack::ATTACKER);
        scope.bind(
            *events::Attack::ATTACKER,
            Term::Var(datalog::constants::X_VAR),
        );
        let subject = scope.subject();
        assert_eq!(
            to_datalog_as(&has, &mut scope, subject),
            Ok(vec![Literal::Pos(Atom {
                rel: Rel("has"),
                terms: vec![
                    Term::Var(datalog::constants::X_VAR),
                    Term::Val(Value::Sym("tapped"))
                ],
            })])
        );
    }

    #[test]
    fn at_least_one_matching_object_is_a_join_over_a_fresh_variable() {
        let mut scope = Scope::new("509.1a/declare-blocker");
        let subject = scope.subject();
        let swamp = card_text::count(logic::Filter::card_type(terms::CardType::Land))
            .is(terms::Value(1).or_more());
        assert_eq!(
            to_datalog_as(&swamp, &mut scope, subject),
            Ok(vec![Literal::Pos(Atom {
                rel: Rel("card_type"),
                terms: vec![Term::Var("V0"), Term::Val(Value::Sym("Land"))],
            })])
        );
    }

    #[test]
    fn controlled_by_the_defending_player_joins_on_the_attacked_player() {
        let mut scope = Scope::new("509.1a/declare-blocker");
        scope.bind(
            *events::DeclareBlocker::ATTACKER,
            Term::Var(datalog::constants::Y_VAR),
        );
        let subject = scope.subject();
        let attacker = events::DeclareBlocker::ATTACKER;
        let controlled =
            card_text::points_to::<terms::Controller>(terms::ArgRef::DefendingPlayerOf(attacker));
        assert_eq!(
            to_datalog_as(&controlled, &mut scope, subject),
            Ok(vec![
                Literal::Pos(Atom {
                    rel: Rel("attacking_player"),
                    terms: vec![Term::Var(datalog::constants::Y_VAR), Term::Var("V1")],
                }),
                Literal::Pos(Atom {
                    rel: Rel("controller"),
                    terms: vec![Term::Var(datalog::constants::X_VAR), Term::Var("V1")],
                }),
            ])
        );
    }

    #[test]
    fn negated_component_and_of_flip_the_atom() {
        let mut scope = Scope::new("508.1a/attack");
        scope.bind(
            *events::Attack::ATTACKER,
            Term::Var(datalog::constants::X_VAR),
        );
        let subject = scope.subject();
        let negated = !card_text::has::<terms::Creature>().of(events::Attack::ATTACKER);
        assert_eq!(
            to_datalog_as(&negated, &mut scope, subject),
            Ok(vec![Literal::Neg(Atom {
                rel: Rel("has"),
                terms: vec![
                    Term::Var(datalog::constants::X_VAR),
                    Term::Val(Value::Sym("creature"))
                ],
            })])
        );
        let flying = terms::KeywordId("702.9/flying");
        let keyword = card_text::has_keyword(flying).of(events::Attack::ATTACKER);
        assert_eq!(
            to_datalog_as(&keyword, &mut scope, subject),
            Ok(vec![Literal::Pos(Atom {
                rel: Rel("has_keyword"),
                terms: vec![
                    Term::Var(datalog::constants::X_VAR),
                    Term::Val(Value::Sym(*flying))
                ],
            })])
        );
    }

    #[test]
    fn all_concatenates_and_any_uses_a_fresh_holds_rule() {
        let mut scope = Scope::new("test/compounds");
        let subject = scope.subject();
        let both = card_text::has::<terms::Creature>() & card_text::has::<terms::Tapped>();
        let literals = to_datalog_as(&both, &mut scope, subject).unwrap();
        assert_eq!(literals.len(), 2);
        assert_eq!(scope.take_rules(), Vec::<Rule>::new());

        let either = card_text::has::<terms::Creature>() | card_text::has::<terms::Tapped>();
        let literals = to_datalog_as(&either, &mut scope, subject).unwrap();
        let rules = scope.take_rules();
        let head = |name| Atom {
            rel: Rel(name),
            terms: vec![
                Term::Var(datalog::constants::X_VAR),
                Term::Var(datalog::constants::Y_VAR),
            ],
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
                    terms: vec![
                        Term::Var(datalog::constants::X_VAR),
                        Term::Val(Value::Sym("creature"))
                    ],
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
        let compound = card_text::has::<terms::Creature>() & card_text::has::<terms::Tapped>();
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
        let condition = card_text::has::<terms::Owner>();
        assert_eq!(
            to_datalog_as(&condition, &mut scope, subject),
            Err(EngineError::Untranslatable {
                what: "Condition::Has",
            })
        );
        let _ = ToDatalog::to_datalog(&condition, &mut scope);
    }
}
