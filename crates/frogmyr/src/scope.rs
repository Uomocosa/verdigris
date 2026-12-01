use std::collections::HashMap;

use crate::Atom;
use crate::Literal;
use crate::Rel;
use crate::Rule;
use crate::Term;

pub struct Scope {
    event: &'static str,
    args: HashMap<&'static str, Term>,
    next_hold: usize,
    helper_rules: Vec<Rule>,
}

impl Scope {
    #[must_use]
    pub fn new(event: &'static str) -> Self {
        Self {
            event,
            args: HashMap::new(),
            next_hold: 0,
            helper_rules: Vec::new(),
        }
    }

    #[must_use]
    pub const fn event(&self) -> &'static str {
        self.event
    }

    #[must_use]
    pub const fn subject(&self) -> Term {
        Term::Var("C")
    }

    #[must_use]
    pub const fn player(&self) -> Term {
        Term::Var("P")
    }

    #[must_use]
    pub fn arg(&mut self, id: &'static str) -> Term {
        let next = self.args.len();
        *self
            .args
            .entry(id)
            .or_insert_with(|| Term::Var(Box::leak(format!("V{next}").into_boxed_str())))
    }

    pub fn bind(&mut self, id: &'static str, variable: Term) {
        self.args.insert(id, variable);
    }

    #[must_use]
    pub fn fresh_holds(&mut self) -> Rel {
        let name: &'static str = Box::leak(format!("holds_{}", self.next_hold).into_boxed_str());
        self.next_hold = self.next_hold.saturating_add(1);
        Rel(name)
    }

    pub fn push_rule(&mut self, rule: Rule) {
        self.helper_rules.push(rule);
    }

    #[must_use]
    pub fn take_rules(&mut self) -> Vec<Rule> {
        std::mem::take(&mut self.helper_rules)
    }

    #[must_use]
    pub fn canonicalize(&self, rules: Vec<Rule>) -> Vec<Rule> {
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
}

#[cfg(test)]
mod tests {
    use crate::Atom;
    use crate::CmpOp;
    use crate::Literal;
    use crate::Rel;
    use crate::Rule;
    use crate::Term;
    use crate::Value;

    use super::Scope;

    #[test]
    fn test_usage() {
        let mut scope = Scope::new("120.3/deal-damage");
        assert_eq!(scope.event(), "120.3/deal-damage");
        assert_eq!(scope.subject(), Term::Var("C"));
        assert_eq!(scope.player(), Term::Var("P"));
        let amount = scope.arg("amount");
        let again = scope.arg("amount");
        assert_eq!(amount, again);
        assert_ne!(amount, scope.arg("other"));
        assert_ne!(scope.fresh_holds(), scope.fresh_holds());
        scope.bind("amount", Term::Var("C"));
        assert_eq!(scope.arg("amount"), Term::Var("C"));
        assert_ne!(scope.arg("other"), Term::Var("C"));
    }

    #[test]
    fn helper_rules_are_drained_once() {
        let mut scope = Scope::new("test/helper-rules");
        let rule = Rule {
            head: Atom {
                rel: scope.fresh_holds(),
                terms: vec![scope.subject(), scope.player()],
            },
            body: Vec::new(),
        };
        scope.push_rule(rule.clone());
        assert_eq!(scope.take_rules(), vec![rule]);
        assert_eq!(scope.take_rules(), Vec::<Rule>::new());
    }

    #[test]
    fn canonicalize_renames_in_first_appearance_order_and_sorts() {
        let later = Rule {
            head: Atom {
                rel: Rel("violates"),
                terms: vec![Term::Var("E"), Term::Var("C"), Term::Var("P")],
            },
            body: vec![
                Literal::Pos(Atom {
                    rel: Rel("candidate"),
                    terms: vec![Term::Var("E"), Term::Var("C"), Term::Var("P")],
                }),
                Literal::Cmp(Term::Var("A"), CmpOp::Eq, Term::Val(Value::Int(0))),
            ],
        };
        let earlier = Rule {
            head: Atom {
                rel: Rel("candidate"),
                terms: vec![Term::Val(Value::Int(1)), Term::Val(Value::Int(2))],
            },
            body: Vec::new(),
        };
        let canonical = Scope::new("120.3/deal-damage").canonicalize(vec![later, earlier.clone()]);
        assert_eq!(
            canonical,
            vec![
                earlier,
                Rule {
                    head: Atom {
                        rel: Rel("violates"),
                        terms: vec![Term::Var("V0"), Term::Var("V1"), Term::Var("V2")],
                    },
                    body: vec![
                        Literal::Pos(Atom {
                            rel: Rel("candidate"),
                            terms: vec![Term::Var("V0"), Term::Var("V1"), Term::Var("V2")],
                        }),
                        Literal::Cmp(Term::Var("V3"), CmpOp::Eq, Term::Val(Value::Int(0))),
                    ],
                }
            ]
        );
    }
}
