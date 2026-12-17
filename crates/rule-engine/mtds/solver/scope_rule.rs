use bevy::prelude::Entity;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;

use crate::datalog;

pub fn scope_rule(rule: &mut Rule, scope: datalog::SourceScope, source: Entity) {
    let specialize = |atom: &mut Atom, var: &'static str| {
        for term in &mut atom.terms {
            if *term == Term::Var(var) {
                *term = Term::Val(Value::Entity(source.to_bits()));
            }
        }
    };
    match scope {
        datalog::SourceScope::Card | datalog::SourceScope::Holder => {
            let var = if scope == datalog::SourceScope::Card {
                datalog::Solver::CARD_VAR
            } else {
                datalog::Solver::PLAYER_VAR
            };
            specialize(&mut rule.head, var);
            for literal in &mut rule.body {
                match literal {
                    Literal::Pos(atom) | Literal::Neg(atom) => specialize(atom, var),
                    Literal::Cmp(_, _, _) => {}
                    Literal::Count { body, .. } => {
                        for atom in body {
                            specialize(atom, var);
                        }
                    }
                }
            }
        }
        datalog::SourceScope::Controller | datalog::SourceScope::Owner => {
            let relation = match scope {
                datalog::SourceScope::Controller => datalog::Solver::CONTROLLER,
                _ => datalog::Solver::OWNER,
            };
            rule.body.push(Literal::Pos(Atom {
                rel: relation,
                terms: vec![
                    Term::Var(datalog::Solver::CARD_VAR),
                    Term::Val(Value::Entity(source.to_bits())),
                ],
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Rel;
    use frogmyr::Rule;
    use frogmyr::Term;
    use frogmyr::Value;

    use crate::datalog;

    use super::scope_rule;

    #[test]
    fn test_usage() {
        let source = Entity::PLACEHOLDER;
        let mut rule = Rule {
            head: Atom {
                rel: Rel("violates"),
                terms: vec![
                    Term::Val(Value::Sym("509.1a/declare-blocker")),
                    Term::Var(datalog::Solver::CARD_VAR),
                    Term::Var(datalog::Solver::PLAYER_VAR),
                    Term::Val(Value::Sym("702.9b/blockers")),
                ],
            },
            body: vec![
                Literal::Pos(Atom {
                    rel: Rel("candidate"),
                    terms: vec![
                        Term::Val(Value::Sym("509.1a/declare-blocker")),
                        Term::Var(datalog::Solver::CARD_VAR),
                        Term::Var(datalog::Solver::PLAYER_VAR),
                    ],
                }),
                Literal::Neg(Atom {
                    rel: Rel("holds_0"),
                    terms: vec![
                        Term::Var(datalog::Solver::CARD_VAR),
                        Term::Var(datalog::Solver::PLAYER_VAR),
                    ],
                }),
            ],
        };
        scope_rule(&mut rule, datalog::SourceScope::Holder, source);
        assert_eq!(
            rule.head.terms,
            vec![
                Term::Val(Value::Sym("509.1a/declare-blocker")),
                Term::Var(datalog::Solver::CARD_VAR),
                Term::Val(Value::Entity(source.to_bits())),
                Term::Val(Value::Sym("702.9b/blockers")),
            ]
        );
        assert!(rule.body.iter().all(|literal| match literal {
            Literal::Pos(atom) | Literal::Neg(atom) =>
                !atom.terms.contains(&Term::Var(datalog::Solver::PLAYER_VAR)),
            Literal::Cmp(_, _, _) | Literal::Count { .. } => true,
        }));
        let mut plain = Rule {
            head: Atom {
                rel: Rel("waived"),
                terms: vec![Term::Var(datalog::Solver::CARD_VAR)],
            },
            body: Vec::new(),
        };
        scope_rule(&mut plain, datalog::SourceScope::Controller, source);
        assert_eq!(plain.body.len(), 1);
    }
}
