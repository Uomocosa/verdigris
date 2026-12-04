use std::collections::HashMap;

use crate::Atom;
use crate::Literal;
use crate::Rule;
use crate::Scope;
use crate::Term;

pub fn canonicalize(_scope: &Scope, rules: Vec<Rule>) -> Vec<Rule> {
    let mut renamed: HashMap<&'static str, &'static str> = HashMap::new();
    let mut next: usize = 0;
    {
        let mut visit = |term: &Term| {
            if let Term::Var(name) = term
                && let std::collections::hash_map::Entry::Vacant(entry) = renamed.entry(*name)
            {
                let value: &'static str = Box::leak(format!("V{next}").into_boxed_str());
                entry.insert(value);
                next = next.saturating_add(1);
            }
        };
        for rule in &rules {
            for term in &rule.head.terms {
                visit(term);
            }
            for literal in &rule.body {
                match literal {
                    Literal::Pos(atom) | Literal::Neg(atom) => {
                        for term in &atom.terms {
                            visit(term);
                        }
                    }
                    Literal::Cmp(left, _, right) => {
                        visit(left);
                        visit(right);
                    }
                    Literal::Count { output, body } => {
                        visit(&Term::Var(output));
                        for atom in body {
                            for term in &atom.terms {
                                visit(term);
                            }
                        }
                    }
                }
            }
        }
    }
    let map_term = |term: &Term| match term {
        Term::Var(name) => Term::Var(renamed.get(name).copied().unwrap_or(*name)),
        Term::Val(value) => Term::Val(*value),
    };
    let mut canonical = Vec::with_capacity(rules.len());
    for rule in rules {
        let head = Atom {
            rel: rule.head.rel,
            terms: rule.head.terms.iter().map(&map_term).collect(),
        };
        let body = rule
            .body
            .into_iter()
            .map(|literal| match literal {
                Literal::Pos(atom) => Literal::Pos(Atom {
                    rel: atom.rel,
                    terms: atom.terms.iter().map(&map_term).collect(),
                }),
                Literal::Neg(atom) => Literal::Neg(Atom {
                    rel: atom.rel,
                    terms: atom.terms.iter().map(&map_term).collect(),
                }),
                Literal::Cmp(left, op, right) => {
                    Literal::Cmp(map_term(&left), op, map_term(&right))
                }
                Literal::Count { output, body } => Literal::Count {
                    output: renamed.get(output).copied().unwrap_or(output),
                    body: body
                        .into_iter()
                        .map(|atom| Atom {
                            rel: atom.rel,
                            terms: atom.terms.iter().map(&map_term).collect(),
                        })
                        .collect(),
                },
            })
            .collect();
        canonical.push(Rule { head, body });
    }
    canonical.sort();
    canonical
}

#[cfg(test)]
mod tests {
    use crate::Atom;
    use crate::Rel;
    use crate::Rule;
    use crate::Scope;
    use crate::Term;

    use super::canonicalize;

    #[test]
    fn test_usage() {
        let rule = Rule {
            head: Atom {
                rel: Rel("p"),
                terms: vec![Term::Var("X")],
            },
            body: Vec::new(),
        };
        assert_eq!(
            canonicalize(&Scope::new("test/canonicalize"), vec![rule]),
            vec![Rule {
                head: Atom {
                    rel: Rel("p"),
                    terms: vec![Term::Var("V0")],
                },
                body: Vec::new(),
            }]
        );
    }
}
