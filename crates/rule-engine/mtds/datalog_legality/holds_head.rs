use frogmyr::Atom;
use frogmyr::Term;

use crate::legality;

pub fn holds_head(index: usize) -> Atom {
    Atom {
        rel: legality::DatalogLegality::holds_name(index),
        terms: vec![
            Term::Var(legality::DatalogLegality::CARD_VAR),
            Term::Var(legality::DatalogLegality::PLAYER_VAR),
        ],
    }
}

#[cfg(test)]
mod tests {
    use crate::legality;
    use frogmyr::Atom;
    use frogmyr::Rel;
    use frogmyr::Term;

    use super::holds_head;

    #[test]
    fn test_usage() {
        assert_eq!(
            holds_head(2),
            Atom {
                rel: Rel("holds_2"),
                terms: vec![
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                ],
            }
        );
    }

    #[test]
    fn holds_names_are_unbounded() {
        let past = holds_head(64);
        let far = holds_head(500);
        assert_eq!(*past.rel, "holds_64");
        assert_eq!(*far.rel, "holds_500");
        assert_ne!(past.rel, far.rel);
        assert_eq!(legality::DatalogLegality::holds_index(past.rel), Some(64));
        assert_eq!(legality::DatalogLegality::holds_index(far.rel), Some(500));
        assert_eq!(
            legality::DatalogLegality::holds_index(Rel("candidate")),
            None
        );
    }
}
