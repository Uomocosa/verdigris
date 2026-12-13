use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;

pub fn trigger_leaf(
    candidate: &Atom,
    holds: &mut Vec<Rule>,
    next_hold: &mut usize,
    literals: Vec<Literal>,
) -> Atom {
    use crate::legality::DatalogLegality as L;

    let head = Atom {
        rel: L::holds_name(*next_hold),
        terms: vec![Term::Var(L::SPELL_VAR), Term::Var(L::CASTER_VAR)],
    };
    *next_hold = next_hold.saturating_add(1);
    let mut body = vec![Literal::Pos(candidate.clone())];
    body.extend(literals);
    holds.push(Rule {
        head: head.clone(),
        body,
    });
    head
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;

    use super::trigger_leaf;

    #[test]
    fn test_usage() {
        use crate::legality::DatalogLegality as L;

        let candidate = Atom {
            rel: L::CAST_TRIGGER_CANDIDATE,
            terms: vec![Term::Var(L::SPELL_VAR), Term::Var(L::CASTER_VAR)],
        };
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let head = trigger_leaf(
            &candidate,
            &mut holds,
            &mut next_hold,
            vec![Literal::Pos(Atom {
                rel: L::ON_STACK,
                terms: vec![Term::Var(L::SPELL_VAR)],
            })],
        );
        assert_eq!(head.rel, L::holds_name(0));
        assert_eq!(next_hold, 1);
        assert_eq!(
            holds,
            vec![frogmyr::Rule {
                head,
                body: vec![
                    Literal::Pos(candidate),
                    Literal::Pos(Atom {
                        rel: L::ON_STACK,
                        terms: vec![Term::Var(L::SPELL_VAR)],
                    }),
                ],
            }]
        );
    }
}
