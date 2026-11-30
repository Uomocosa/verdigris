use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Program;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::rules::traits::event::Event;

use crate::legality;

pub fn base_rules<E: Event>() -> Vec<Rule> {
    let candidate = legality::DatalogLegality::candidate_for::<E>();
    let candidate_head = candidate.head.clone();
    let mut rules = vec![candidate];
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
            Literal::Pos(candidate_head),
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
            "one translated violates rule per restriction plus the card-side veto"
        );
        assert_eq!(
            rules.iter().filter(|rule| rule.head.rel.starts_with("holds_")).count(),
            8,
            "one translated holds rule per Play restriction"
        );
        assert_eq!(
            base_rules::<events::Attack>().len(),
            12,
            "candidate plus six translated holds plus four translated violates plus the card-side veto"
        );
    }
}
