use std::collections::HashMap;

use atomic_delegate_macros::atomic_delegates;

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
    pub fn arg(&mut self, id: &'static str) -> Term {
        let next = self.args.len();
        *self
            .args
            .entry(id)
            .or_insert_with(|| Term::Var(Box::leak(format!("V{next}").into_boxed_str())))
    }

    #[must_use]
    pub fn fresh_var(&mut self) -> Term {
        let id: &'static str = Box::leak(format!("_object_{}", self.args.len()).into_boxed_str());
        self.arg(id)
    }

    #[must_use]
    pub fn fresh_holds(&mut self) -> Rel {
        let name: &'static str = Box::leak(format!("holds_{}", self.next_hold).into_boxed_str());
        self.next_hold = self.next_hold.saturating_add(1);
        Rel(name)
    }
}

#[rustfmt::skip]
impl Scope {
    #[must_use]
    pub const fn event(&self) -> &'static str { self.event }
    #[must_use]
    pub const fn subject(&self) -> Term { Term::Var("C") }
    #[must_use]
    pub const fn player(&self) -> Term { Term::Var("P") }
    pub fn bind(&mut self, id: &'static str, variable: Term) { self.args.insert(id, variable); }
    pub fn push_rule(&mut self, rule: Rule) { self.helper_rules.push(rule); }
    #[must_use]
    pub fn take_rules(&mut self) -> Vec<Rule> { std::mem::take(&mut self.helper_rules) }
}

#[atomic_delegates]
impl Scope {
    #[must_use]
    pub fn canonicalize(&self, rules: Vec<Rule>) -> Vec<Rule> {}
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
        assert_ne!(scope.fresh_var(), scope.fresh_var());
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
