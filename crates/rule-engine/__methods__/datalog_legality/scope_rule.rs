use bevy::prelude::Entity;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;

use crate::legality;

pub fn scope_rule(rule: &mut Rule, scope: legality::SourceScope, source: Entity) {
    let specialize = |atom: &mut Atom, var: &'static str| {
        for term in &mut atom.terms {
            if *term == Term::Var(var) {
                *term = Term::Val(Value::Entity(source.to_bits()));
            }
        }
    };
    match scope {
        legality::SourceScope::Card | legality::SourceScope::Holder => {
            let var = if scope == legality::SourceScope::Card {
                legality::DatalogLegality::CARD_VAR
            } else {
                legality::DatalogLegality::PLAYER_VAR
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
        legality::SourceScope::Controller | legality::SourceScope::Owner => {
            let relation = match scope {
                legality::SourceScope::Controller => legality::DatalogLegality::CONTROLLER,
                _ => legality::DatalogLegality::OWNER,
            };
            rule.body.push(Literal::Pos(Atom {
                rel: relation,
                terms: vec![
                    Term::Var(legality::DatalogLegality::CARD_VAR),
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

    use crate::legality;

    use super::scope_rule;

    #[test]
    fn test_usage() {
        let source = Entity::PLACEHOLDER;
        let mut rule = Rule {
            head: Atom {
                rel: Rel("violates"),
                terms: vec![
                    Term::Val(Value::Sym("509.1a/declare-blocker")),
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                    Term::Val(Value::Sym("702.9b/blockers")),
                ],
            },
            body: vec![
                Literal::Pos(Atom {
                    rel: Rel("candidate"),
                    terms: vec![
                        Term::Val(Value::Sym("509.1a/declare-blocker")),
                        Term::Var(legality::DatalogLegality::CARD_VAR),
                        Term::Var(legality::DatalogLegality::PLAYER_VAR),
                    ],
                }),
                Literal::Neg(Atom {
                    rel: Rel("holds_0"),
                    terms: vec![
                        Term::Var(legality::DatalogLegality::CARD_VAR),
                        Term::Var(legality::DatalogLegality::PLAYER_VAR),
                    ],
                }),
            ],
        };
        scope_rule(&mut rule, legality::SourceScope::Holder, source);
        assert_eq!(
            rule.head.terms,
            vec![
                Term::Val(Value::Sym("509.1a/declare-blocker")),
                Term::Var(legality::DatalogLegality::CARD_VAR),
                Term::Val(Value::Entity(source.to_bits())),
                Term::Val(Value::Sym("702.9b/blockers")),
            ]
        );
        assert!(rule.body.iter().all(|literal| match literal {
            Literal::Pos(atom) | Literal::Neg(atom) =>
                !atom.terms.contains(&Term::Var(legality::DatalogLegality::PLAYER_VAR)),
            Literal::Cmp(_, _, _) | Literal::Count { .. } => true,
        }));
        let mut plain = Rule {
            head: Atom {
                rel: Rel("waived"),
                terms: vec![Term::Var(legality::DatalogLegality::CARD_VAR)],
            },
            body: Vec::new(),
        };
        scope_rule(&mut plain, legality::SourceScope::Controller, source);
        assert_eq!(plain.body.len(), 1);
    }
}
