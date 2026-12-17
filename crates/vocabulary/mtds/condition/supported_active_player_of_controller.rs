use crate::datalog;
use crate::logic;
use crate::terms;

use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Scope;
use frogmyr::Term;
use frogmyr::Value;

pub fn supported_active_player_of_controller(
    condition: &logic::Condition,
    scope: &mut Scope,
    subject: Term,
) -> Option<Vec<Literal>> {
    let logic::Condition::ActivePlayer(terms::ArgRef::ControllerOf(_)) = condition else {
        return None;
    };
    let head = Atom {
        rel: scope.fresh_holds(),
        terms: vec![subject, scope.player()],
    };
    let controller = Term::Var("W");
    scope.push_rule(Rule {
        head: head.clone(),
        body: vec![
            Literal::Pos(Atom {
                rel: datalog::constants::CANDIDATE,
                terms: vec![
                    Term::Val(Value::Sym(scope.event())),
                    subject,
                    scope.player(),
                ],
            }),
            Literal::Pos(Atom {
                rel: datalog::constants::CONTROLLER,
                terms: vec![subject, controller],
            }),
            Literal::Pos(Atom {
                rel: datalog::constants::ACTIVE,
                terms: vec![controller],
            }),
        ],
    });
    Some(vec![Literal::Pos(head)])
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;

    use super::supported_active_player_of_controller;

    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Rel;
    use frogmyr::Rule;
    use frogmyr::Scope;
    use frogmyr::Term;
    use frogmyr::Value;

    #[test]
    fn test_usage() {
        let mut scope = Scope::new(*events::Attack::ID);
        scope.bind(
            *events::Attack::ATTACKER,
            Term::Var(datalog::constants::X_VAR),
        );
        scope.bind(
            *events::Attack::PLAYER,
            Term::Var(datalog::constants::Y_VAR),
        );
        let condition = logic::Condition::ActivePlayer(events::Attack::ATTACKER.controller());
        let subject = scope.subject();
        let literals = supported_active_player_of_controller(&condition, &mut scope, subject);
        assert_eq!(
            literals,
            Some(vec![Literal::Pos(Atom {
                rel: Rel("holds_0"),
                terms: vec![
                    Term::Var(datalog::constants::X_VAR),
                    Term::Var(datalog::constants::Y_VAR)
                ],
            })])
        );
        assert_eq!(
            scope.take_rules(),
            vec![Rule {
                head: Atom {
                    rel: Rel("holds_0"),
                    terms: vec![
                        Term::Var(datalog::constants::X_VAR),
                        Term::Var(datalog::constants::Y_VAR)
                    ],
                },
                body: vec![
                    Literal::Pos(Atom {
                        rel: Rel("candidate"),
                        terms: vec![
                            Term::Val(Value::Sym(*events::Attack::ID)),
                            Term::Var(datalog::constants::X_VAR),
                            Term::Var(datalog::constants::Y_VAR),
                        ],
                    }),
                    Literal::Pos(Atom {
                        rel: datalog::constants::CONTROLLER,
                        terms: vec![Term::Var(datalog::constants::X_VAR), Term::Var("W")],
                    }),
                    Literal::Pos(Atom {
                        rel: datalog::constants::ACTIVE,
                        terms: vec![Term::Var("W")],
                    }),
                ],
            }]
        );
    }
}
