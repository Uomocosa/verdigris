use std::collections::BTreeSet;

use crate::Literal;
use crate::Program;
use crate::Rel;

pub fn input_relations(program: &Program) -> BTreeSet<Rel> {
    let mut relations = BTreeSet::new();
    for rule in &program.rules {
        relations.insert(rule.head.rel);
        for literal in &rule.body {
            match literal {
                Literal::Pos(atom) | Literal::Neg(atom) => {
                    relations.insert(atom.rel);
                }
                Literal::Cmp(..) => {}
                Literal::Count { body: counted, .. } => {
                    for atom in counted {
                        relations.insert(atom.rel);
                    }
                }
            }
        }
    }
    relations
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::Atom;
    use crate::Literal;
    use crate::Program;
    use crate::Rel;
    use crate::Rule;
    use crate::Term;

    use super::input_relations;

    #[test]
    fn test_usage() {
        let program = Program {
            rules: vec![
                Rule {
                    head: Atom {
                        rel: Rel("reachable"),
                        terms: vec![Term::Var("Y")],
                    },
                    body: vec![
                        Literal::Pos(Atom {
                            rel: Rel("reachable"),
                            terms: vec![Term::Var("X")],
                        }),
                        Literal::Pos(Atom {
                            rel: Rel("edge"),
                            terms: vec![Term::Var("X"), Term::Var("Y")],
                        }),
                        Literal::Neg(Atom {
                            rel: Rel("blocked"),
                            terms: vec![Term::Var("X")],
                        }),
                    ],
                },
                Rule {
                    head: Atom {
                        rel: Rel("blocked"),
                        terms: vec![Term::Var("X")],
                    },
                    body: vec![Literal::Count {
                        output: "N",
                        body: vec![Atom {
                            rel: Rel("node"),
                            terms: vec![Term::Var("X")],
                        }],
                    }],
                },
            ],
        };
        assert_eq!(
            input_relations(&program),
            BTreeSet::from([Rel("blocked"), Rel("edge"), Rel("node"), Rel("reachable")])
        );
        assert_eq!(input_relations(&Program::default()), BTreeSet::new());
    }
}
