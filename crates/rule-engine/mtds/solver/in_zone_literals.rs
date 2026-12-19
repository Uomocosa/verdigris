use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;

use crate::datalog;

pub fn in_zone_literals(zone: vocabulary::terms::ZoneName, subject: &'static str) -> Vec<Literal> {
    if matches!(
        zone,
        vocabulary::terms::ZoneName::Exile | vocabulary::terms::ZoneName::Stack
    ) {
        return datalog::Solver::shared_zone_literals(zone, subject);
    }
    vec![Literal::Pos(Atom {
        rel: datalog::Solver::IN_ZONE,
        terms: vec![
            Term::Var(subject),
            Term::Val(Value::Sym(datalog::Solver::zone_name(zone))),
            Term::Var(datalog::Solver::Y_VAR),
        ],
    })]
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use crate::datalog;
    use crate::zones;

    use super::in_zone_literals;

    #[test]
    fn test_usage() {
        let in_graveyard = in_zone_literals(zones::ZoneName::Graveyard, "X");
        assert_eq!(
            in_graveyard,
            vec![Literal::Pos(Atom {
                rel: datalog::Solver::IN_ZONE,
                terms: vec![
                    Term::Var("X"),
                    Term::Val(Value::Sym("Graveyard")),
                    Term::Var(datalog::Solver::Y_VAR),
                ],
            })]
        );
        let in_exile = in_zone_literals(zones::ZoneName::Exile, "X");
        assert_eq!(in_exile.len(), 2);
        assert!(in_exile.iter().any(|literal| matches!(
            literal,
            Literal::Pos(atom) if *atom.rel == *datalog::Solver::ZONE_NAME
        )));
    }
}
