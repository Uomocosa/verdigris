use frogmyr::Atom;
use frogmyr::EngineError;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Scope;
use frogmyr::Term;
use frogmyr::Value;
use frogmyr::traits::to_datalog::ToDatalog;

use crate::datalog::constants::CANDIDATE;
use crate::datalog::constants::VIOLATES;
use crate::datalog::constants::WAIVED;
use crate::rules;

pub fn to_datalog(
    statement: &rules::Statement<rules::RestrictionId>,
    scope: &mut Scope,
) -> Result<Vec<Rule>, EngineError> {
    let event = Term::Val(Value::Sym(scope.event()));
    let card = Term::Val(Value::from(statement.id));
    let subject = scope.subject();
    let player = scope.player();
    let condition = (!statement.condition.clone()).to_datalog(scope)?;
    let mut rules = scope.take_rules();
    let mut body = Vec::with_capacity(condition.len().saturating_add(2));
    body.push(Literal::Pos(Atom {
        rel: CANDIDATE,
        terms: vec![event, subject, player],
    }));
    body.extend(condition);
    if !statement.unwaivable {
        body.push(Literal::Neg(Atom {
            rel: WAIVED,
            terms: vec![event, subject, player, card],
        }));
    }
    rules.push(Rule {
        head: Atom {
            rel: VIOLATES,
            terms: vec![event, subject, player, card],
        },
        body,
    });
    Ok(rules)
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::CmpOp;
    use frogmyr::Literal;
    use frogmyr::Rule;
    use frogmyr::Scope;
    use frogmyr::Term;
    use frogmyr::Value;

    use crate::datalog::constants::CANDIDATE;
    use crate::datalog::constants::VIOLATES;
    use crate::datalog::constants::WAIVED;
    use crate::rules;

    use super::to_datalog;

    #[test]
    fn test_usage() {
        let restriction = rules::RestrictionId::rule("120.8/zero-damage")
            .restriction(!rules::ArgId("amount").is_amount(rules::exactly(0)));
        let mut scope = Scope::new("120.3/deal-damage");
        let event = Term::Val(Value::Sym("120.3/deal-damage"));
        let card = Term::Val(Value::Sym("120.8/zero-damage"));
        assert_eq!(
            to_datalog(&restriction, &mut scope),
            Ok(vec![Rule {
                head: Atom {
                    rel: VIOLATES,
                    terms: vec![event, Term::Var("C"), Term::Var("P"), card],
                },
                body: vec![
                    Literal::Pos(Atom {
                        rel: CANDIDATE,
                        terms: vec![event, Term::Var("C"), Term::Var("P")],
                    }),
                    Literal::Cmp(Term::Var("V0"), CmpOp::Eq, Term::Val(Value::Int(0))),
                    Literal::Neg(Atom {
                        rel: WAIVED,
                        terms: vec![event, Term::Var("C"), Term::Var("P"), card],
                    }),
                ],
            }])
        );
    }

    #[test]
    fn unwaivable_restrictions_have_no_waiver_literal() {
        let restriction = rules::RestrictionId::rule("305.3/not-own-turn")
            .restriction(!rules::card_type(crate::cards::CardType::Land))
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
