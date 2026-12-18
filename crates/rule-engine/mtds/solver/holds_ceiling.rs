use frogmyr::Literal;
use frogmyr::Rule;

use crate::datalog;

pub fn holds_ceiling(rules: &[Rule]) -> usize {
    rules
        .iter()
        .flat_map(|rule| {
            std::iter::once(rule.head.rel).chain(rule.body.iter().filter_map(
                |literal| match literal {
                    Literal::Pos(atom) | Literal::Neg(atom) => Some(atom.rel),
                    Literal::Cmp(_, _, _) | Literal::Count { .. } => None,
                },
            ))
        })
        .filter_map(datalog::Solver::holds_index)
        .max()
        .map_or(0, |highest| highest.saturating_add(1))
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Rel;
    use frogmyr::Rule;

    use super::holds_ceiling;

    #[test]
    fn test_usage() {
        fn rule(head: &'static str, body: &[&'static str]) -> Rule {
            Rule {
                head: Atom {
                    rel: Rel(head),
                    terms: Vec::new(),
                },
                body: body
                    .iter()
                    .map(|rel| {
                        Literal::Pos(Atom {
                            rel: Rel(rel),
                            terms: Vec::new(),
                        })
                    })
                    .collect(),
            }
        }

        assert_eq!(holds_ceiling(&[]), 0);
        assert_eq!(holds_ceiling(&[rule("violates", &[])]), 0);
        assert_eq!(holds_ceiling(&[rule("holds_2", &[])]), 3);
        assert_eq!(
            holds_ceiling(&[rule("holds_2", &["holds_5"]), rule("holds_0", &[])]),
            6
        );
    }
}
