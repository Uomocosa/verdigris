use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Program;
use frogmyr::Rel;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::rules::traits::event::Event;

use crate::legality;
use crate::rules;

pub fn base_rules<E: Event>() -> Vec<Rule> {
    let holder_rel = match E::kinds() {
        [_, rules::ArgKind::Player] | [_] => legality::DatalogLegality::PLAYER_FACT,
        _ => legality::DatalogLegality::OBJECT,
    };
    let candidate = Atom {
        rel: Rel("candidate"),
        terms: vec![
            Term::Val(Value::Sym(*E::ID)),
            Term::Var(legality::DatalogLegality::CARD_VAR),
            Term::Var(legality::DatalogLegality::PLAYER_VAR),
        ],
    };
    let mut rules = vec![Rule {
        head: candidate.clone(),
        body: vec![
            Literal::Pos(Atom {
                rel: legality::DatalogLegality::OBJECT,
                terms: vec![Term::Var(legality::DatalogLegality::CARD_VAR)],
            }),
            Literal::Pos(Atom {
                rel: holder_rel,
                terms: vec![Term::Var(legality::DatalogLegality::PLAYER_VAR)],
            }),
        ],
    }];
    rules.extend(legality::DatalogLegality::registry_base::<E>());
    rules.push(Rule {
        head: Atom {
            rel: legality::DatalogLegality::VIOLATES,
            terms: vec![
                Term::Val(Value::Sym(*E::ID)),
                Term::Var(legality::DatalogLegality::CARD_VAR),
                Term::Var(legality::DatalogLegality::PLAYER_VAR),
                Term::Var("I"),
            ],
        },
        body: vec![
            Literal::Pos(candidate),
            Literal::Pos(Atom {
                rel: legality::DatalogLegality::ADDED,
                terms: vec![
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                    Term::Var("I"),
                ],
            }),
            Literal::Neg(Atom {
                rel: legality::DatalogLegality::WAIVED,
                terms: vec![
                    Term::Val(Value::Sym(*E::ID)),
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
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
    use vocabulary::rules::traits::event::Event;

    use super::base_rules;

    #[test]
    fn test_usage() {
        let rules = base_rules::<events::Play>();
        assert!(rules.iter().any(|rule| *rule.head.rel == "candidate"));
        assert_eq!(
            rules.iter().filter(|rule| *rule.head.rel == "violates").count(),
            events::Play::restrictions().len() + 1,
            "one hand-written violates rule per restriction plus the card-side veto"
        );
        assert_eq!(
            base_rules::<events::Attack>().len(),
            6,
            "candidate plus four hand-written violates rules plus the card-side veto"
        );
    }
}
