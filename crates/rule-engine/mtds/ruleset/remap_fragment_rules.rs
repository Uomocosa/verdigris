use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;

use crate::legality;

pub fn remap_fragment_rules(rules: &[Rule], offset: usize) -> Vec<Rule> {
    let remap_holds_atom = |atom: &Atom| {
        legality::DatalogLegality::holds_index(atom.rel)
            .and_then(|index| offset.checked_add(index))
            .map_or_else(
                || atom.clone(),
                |fresh| Atom {
                    rel: legality::DatalogLegality::holds_name(fresh),
                    terms: atom.terms.clone(),
                },
            )
    };
    rules
        .iter()
        .map(|rule| Rule {
            head: remap_holds_atom(&rule.head),
            body: rule
                .body
                .iter()
                .map(|literal| match literal {
                    Literal::Pos(atom) => Literal::Pos(remap_holds_atom(atom)),
                    Literal::Neg(atom) => Literal::Neg(remap_holds_atom(atom)),
                    Literal::Cmp(left, operator, right) => Literal::Cmp(*left, *operator, *right),
                    Literal::Count { output, body } => Literal::Count {
                        output,
                        body: body.iter().map(&remap_holds_atom).collect(),
                    },
                })
                .collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::legality;
    use frogmyr::Literal;
    use frogmyr::Rule;

    use super::remap_fragment_rules;

    #[test]
    fn test_usage() {
        let rules = vec![Rule {
            head: legality::DatalogLegality::holds_head(0),
            body: vec![Literal::Pos(
                legality::DatalogLegality::candidate_for::<events::Play>().head,
            )],
        }];
        let remapped = remap_fragment_rules(&rules, 2);
        assert_eq!(
            remapped[0].head.rel,
            legality::DatalogLegality::holds_name(2)
        );
    }
}
