use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rel;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::rules::traits::event::Event;

use crate::legality;
use crate::rules;

pub fn candidate_for<E: Event>() -> Rule {
    let holder_rel = match E::kinds() {
        [_, rules::ArgKind::Player] | [_] => legality::DatalogLegality::PLAYER_FACT,
        _ => legality::DatalogLegality::OBJECT,
    };
    Rule {
        head: Atom {
            rel: Rel("candidate"),
            terms: vec![
                Term::Val(Value::Sym(*E::ID)),
                Term::Var(legality::DatalogLegality::CARD_VAR),
                Term::Var(legality::DatalogLegality::PLAYER_VAR),
            ],
        },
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
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::legality;
    use frogmyr::Term;
    use frogmyr::Value;
    use vocabulary::rules::traits::event::Event;

    use super::candidate_for;

    #[test]
    fn test_usage() {
        let play = candidate_for::<events::Play>();
        assert_eq!(*play.head.rel, "candidate");
        assert_eq!(
            play.head.terms,
            vec![
                Term::Val(Value::Sym(*events::Play::ID)),
                Term::Var(legality::DatalogLegality::CARD_VAR),
                Term::Var(legality::DatalogLegality::PLAYER_VAR),
            ]
        );
        let blocking = candidate_for::<events::DeclareBlocker>();
        assert_eq!(*blocking.head.rel, "candidate");
        assert_eq!(blocking.body.len(), 2);
    }
}
