use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Program;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event as _;

use crate::datalog;
use crate::datalog::traits::datalog_event::DatalogEvent;
use crate::events;

pub fn base_rules<E: DatalogEvent>() -> Vec<Rule> {
    let mut rules = datalog::Solver::candidate_for::<E>();
    let candidate_head = rules.first().map_or_else(
        || Atom {
            rel: frogmyr::Rel("candidate"),
            terms: Vec::new(),
        },
        |rule| rule.head.clone(),
    );
    rules.extend(datalog::Solver::registry_base::<E>());
    rules.extend(datalog::Ruleset::considered_rules());
    if *E::ID == *events::Cast::ID {
        let head = Atom {
            rel: datalog::Solver::VIOLATES,
            terms: vec![
                Term::Val(Value::Sym(*events::Cast::ID)),
                Term::Var(datalog::Solver::X_VAR),
                Term::Var(datalog::Solver::Y_VAR),
                Term::Val(Value::Sym(events::cast::NOT_IN_HAND.card)),
            ],
        };
        let spell = Term::Var(datalog::Solver::X_VAR);
        rules.push(Rule {
            head: head.clone(),
            body: vec![
                Literal::Pos(candidate_head.clone()),
                Literal::Pos(Atom {
                    rel: datalog::Solver::CAST_FORM,
                    terms: vec![spell, Term::Val(Value::Sym("normal"))],
                }),
                Literal::Neg(Atom {
                    rel: datalog::Solver::NORMAL_ZONE_PERMISSION,
                    terms: vec![spell],
                }),
            ],
        });
        rules.push(Rule {
            head,
            body: vec![
                Literal::Pos(candidate_head.clone()),
                Literal::Pos(Atom {
                    rel: datalog::Solver::CAST_FORM_ALTERNATIVE,
                    terms: vec![spell],
                }),
                Literal::Neg(Atom {
                    rel: datalog::Solver::ANNOUNCED_FORM_USABLE,
                    terms: vec![spell],
                }),
            ],
        });
    }
    rules.push(Rule {
        head: Atom {
            rel: datalog::Solver::VIOLATES,
            terms: vec![
                Term::Val(Value::Sym(*E::ID)),
                Term::Var(datalog::Solver::X_VAR),
                Term::Var(datalog::Solver::Y_VAR),
                Term::Var("I"),
            ],
        },
        body: vec![
            Literal::Pos(candidate_head),
            Literal::Pos(Atom {
                rel: datalog::Solver::ADDED,
                terms: vec![
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Var(datalog::Solver::Y_VAR),
                    Term::Var("I"),
                ],
            }),
            Literal::Neg(Atom {
                rel: datalog::Solver::WAIVED,
                terms: vec![
                    Term::Val(Value::Sym(*E::ID)),
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Var(datalog::Solver::Y_VAR),
                    Term::Var("I"),
                ],
            }),
        ],
    });
    Program { rules }.canonical().rules
}

#[cfg(test)]
mod tests {
    use crate::events;

    use super::base_rules;

    #[test]
    fn test_usage() {
        let rules = base_rules::<events::Play>();
        assert!(rules.iter().any(|rule| *rule.head.rel == "candidate"));
        assert_eq!(
            rules.iter().filter(|rule| *rule.head.rel == "violates").count(),
            9,
            "one translated violates rule per Play restriction plus the card-side veto"
        );
        assert_eq!(
            rules.iter().filter(|rule| rule.head.rel.starts_with("holds_")).count(),
            24,
            "one translated holds rule per Play restriction (each forbid stores a double negation)"
        );
        assert_eq!(
            base_rules::<events::Attack>().len(),
            26,
            "candidate plus fourteen translated holds (the NOT_CONTROLLED forbid is a disjunction) plus four translated violates plus the card-side veto plus six considered fallback rules (601.3e)"
        );
    }
}
