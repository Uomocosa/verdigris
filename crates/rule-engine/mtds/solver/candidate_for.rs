use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rel;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::datalog;
use crate::events;
use crate::rules;

pub fn candidate_for<E: Event>() -> Rule {
    if E::ID == events::MoveToZone::ID {
        return Rule {
            head: Atom {
                rel: Rel("candidate"),
                terms: vec![
                    Term::Val(Value::Sym(*E::ID)),
                    Term::Var(datalog::Solver::CARD_VAR),
                    Term::Var(datalog::Solver::PLAYER_VAR),
                ],
            },
            body: vec![
                Literal::Pos(Atom {
                    rel: datalog::Solver::OBJECT,
                    terms: vec![Term::Var(datalog::Solver::CARD_VAR)],
                }),
                Literal::Pos(Atom {
                    rel: datalog::Solver::ZONE_NAME,
                    terms: vec![Term::Var(datalog::Solver::PLAYER_VAR), Term::Var("Z")],
                }),
            ],
        };
    }
    if E::ID == events::Activate::ID {
        return Rule {
            head: Atom {
                rel: Rel("candidate"),
                terms: vec![
                    Term::Val(Value::Sym(*E::ID)),
                    Term::Var(datalog::Solver::CARD_VAR),
                    Term::Var(datalog::Solver::PLAYER_VAR),
                    Term::Var(datalog::Solver::ABILITY_VAR),
                ],
            },
            body: vec![
                Literal::Pos(Atom {
                    rel: datalog::Solver::OBJECT,
                    terms: vec![Term::Var(datalog::Solver::CARD_VAR)],
                }),
                Literal::Pos(Atom {
                    rel: datalog::Solver::PLAYER_FACT,
                    terms: vec![Term::Var(datalog::Solver::PLAYER_VAR)],
                }),
                Literal::Pos(Atom {
                    rel: datalog::Solver::ACTIVATED_ABILITY,
                    terms: vec![
                        Term::Var(datalog::Solver::CARD_VAR),
                        Term::Var(datalog::Solver::ABILITY_VAR),
                    ],
                }),
            ],
        };
    }
    let holder_rel = match E::kinds() {
        [_, rules::ArgKind::Player] | [_, rules::ArgKind::Player, ..] | [_] => {
            datalog::Solver::PLAYER_FACT
        }
        _ => datalog::Solver::OBJECT,
    };
    Rule {
        head: Atom {
            rel: Rel("candidate"),
            terms: vec![
                Term::Val(Value::Sym(*E::ID)),
                Term::Var(datalog::Solver::CARD_VAR),
                Term::Var(datalog::Solver::PLAYER_VAR),
            ],
        },
        body: vec![
            Literal::Pos(Atom {
                rel: datalog::Solver::OBJECT,
                terms: vec![Term::Var(datalog::Solver::CARD_VAR)],
            }),
            Literal::Pos(Atom {
                rel: holder_rel,
                terms: vec![Term::Var(datalog::Solver::PLAYER_VAR)],
            }),
        ],
    }
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use crate::events;
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    use super::candidate_for;

    #[test]
    fn test_usage() {
        let play = candidate_for::<events::Play>();
        assert_eq!(*play.head.rel, "candidate");
        assert_eq!(
            play.head.terms,
            vec![
                Term::Val(Value::Sym(*events::Play::ID)),
                Term::Var(datalog::Solver::CARD_VAR),
                Term::Var(datalog::Solver::PLAYER_VAR),
            ]
        );
        let blocking = candidate_for::<events::DeclareBlocker>();
        assert_eq!(*blocking.head.rel, "candidate");
        assert_eq!(blocking.body.len(), 2);
        let activation = candidate_for::<events::Activate>();
        assert_eq!(
            activation.body[1],
            Literal::Pos(Atom {
                rel: datalog::Solver::PLAYER_FACT,
                terms: vec![Term::Var(datalog::Solver::PLAYER_VAR)],
            }),
            "Activate's holder is its second (Player) argument, not an object"
        );
        let moving = candidate_for::<events::MoveToZone>();
        assert_eq!(*moving.head.rel, "candidate");
        assert_eq!(
            moving.head.terms,
            vec![
                Term::Val(Value::Sym(*events::MoveToZone::ID)),
                Term::Var(datalog::Solver::CARD_VAR),
                Term::Var(datalog::Solver::PLAYER_VAR),
            ]
        );
        assert_eq!(
            moving.body,
            vec![
                Literal::Pos(Atom {
                    rel: datalog::Solver::OBJECT,
                    terms: vec![Term::Var(datalog::Solver::CARD_VAR)],
                }),
                Literal::Pos(Atom {
                    rel: datalog::Solver::ZONE_NAME,
                    terms: vec![Term::Var(datalog::Solver::PLAYER_VAR), Term::Var("Z"),],
                }),
            ]
        );
    }
}
