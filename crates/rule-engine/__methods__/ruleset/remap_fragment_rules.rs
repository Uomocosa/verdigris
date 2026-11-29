use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rel;
use frogmyr::Rule;

use crate::legality;

pub fn remap_fragment_rules(rules: &[Rule], offset: usize) -> Vec<Rule> {
    let remap_holds_atom = |atom: &Atom| {
        let found =
            legality::DatalogLegality::HOLDS_NAMES.iter().position(|name| Rel(name) == atom.rel);
        found
            .and_then(|index| offset.checked_add(index))
            .and_then(|fresh| legality::DatalogLegality::HOLDS_NAMES.get(fresh).copied())
            .map_or_else(
                || atom.clone(),
                |name| Atom {
                    rel: Rel(name),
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
            head: legality::DatalogLegality::holds_head(0).unwrap(),
            body: vec![Literal::Pos(
                legality::DatalogLegality::candidate_for::<events::Play>().head,
            )],
        }];
        let remapped = remap_fragment_rules(&rules, 2);
        assert_eq!(
            *remapped[0].head.rel,
            legality::DatalogLegality::HOLDS_NAMES[2]
        );
    }
}
