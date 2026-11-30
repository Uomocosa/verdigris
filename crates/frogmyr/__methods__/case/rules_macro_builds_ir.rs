use crate::Atom;
use crate::Case;
use crate::Facts;
use crate::Literal;
use crate::Program;
use crate::Rel;
use crate::Rule;
use crate::Term;
use crate::Value;
use crate::case::{
    __frogmyr_relation_big, __frogmyr_relation_dead, __frogmyr_relation_marked,
    __frogmyr_relation_num, __frogmyr_relation_pair_count, __frogmyr_relation_small, big, dead,
    marked, num, pair_count, small,
};
use crate::rules;

const LAND_CARD: u64 = 13;

pub fn rules_macro_builds_ir() -> Case {
    let comparison = Case::comparison_literal();
    let from_macro: Vec<Rule> = rules![
        big(X) <- num(X), X > 3;
        dead(1) <- 1 > 2;
        pair_count(N) <- count N: num(X);
        small(X) <- num(X), !big(X);
        marked(LAND_CARD) <- num(4);
    ];
    let mut hand_built = comparison.program.rules;
    hand_built.push(Rule {
        head: Atom {
            rel: Rel("pair_count"),
            terms: vec![Term::Var("N")],
        },
        body: vec![Literal::Count {
            output: "N",
            body: vec![Atom {
                rel: Rel("num"),
                terms: vec![Term::Var("X")],
            }],
        }],
    });
    hand_built.push(Rule {
        head: Atom {
            rel: Rel("small"),
            terms: vec![Term::Var("X")],
        },
        body: vec![
            Literal::Pos(Atom {
                rel: Rel("num"),
                terms: vec![Term::Var("X")],
            }),
            Literal::Neg(Atom {
                rel: Rel("big"),
                terms: vec![Term::Var("X")],
            }),
        ],
    });
    hand_built.push(Rule {
        head: Atom {
            rel: Rel("marked"),
            terms: vec![Term::Val(Value::Entity(LAND_CARD))],
        },
        body: vec![Literal::Pos(Atom {
            rel: Rel("num"),
            terms: vec![Term::Val(Value::Int(4))],
        })],
    });
    assert_eq!(from_macro, hand_built);
    let mut facts = Facts::default();
    for value in 1..=5 {
        let (relation, tuple) = num(value);
        let _ = facts.add(relation, tuple);
    }
    let mut expected = facts.clone();
    for value in [4, 5] {
        let (relation, tuple) = big(value);
        let _ = expected.add(relation, tuple);
    }
    let (relation, tuple) = pair_count(5);
    let _ = expected.add(relation, tuple);
    for value in [1, 2, 3] {
        let (relation, tuple) = small(value);
        let _ = expected.add(relation, tuple);
    }
    let (relation, tuple) = marked(LAND_CARD);
    let _ = expected.add(relation, tuple);
    let (relation, tuple) = dead(1);
    assert_eq!(relation, Rel("dead"));
    assert_eq!(tuple, vec![Value::Int(1)]);
    Case {
        name: "rules_macro_builds_ir",
        program: Program { rules: from_macro },
        facts,
        expected,
    }
}

#[cfg(test)]
mod tests {
    use super::rules_macro_builds_ir;

    #[test]
    fn test_usage() {
        let case = rules_macro_builds_ir();
        assert_eq!(case.name, "rules_macro_builds_ir");
        assert_eq!(case.program.rules.len(), 5);
    }
}
