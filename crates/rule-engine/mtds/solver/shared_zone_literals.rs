use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;

use crate::datalog;

pub fn shared_zone_literals(
    zone: vocabulary::terms::ZoneName,
    subject: &'static str,
) -> Vec<Literal> {
    let holder = match zone {
        vocabulary::terms::ZoneName::Exile => "ZE",
        _ => "ZS",
    };
    vec![
        Literal::Pos(Atom {
            rel: datalog::Solver::IN_ZONE,
            terms: vec![
                Term::Var(subject),
                Term::Val(Value::Sym(datalog::Solver::zone_name(zone))),
                Term::Var(holder),
            ],
        }),
        Literal::Pos(Atom {
            rel: datalog::Solver::ZONE_NAME,
            terms: vec![
                Term::Var(holder),
                Term::Val(Value::Sym(datalog::Solver::zone_name(zone))),
            ],
        }),
    ]
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use crate::datalog;
    use crate::zones;

    use super::shared_zone_literals;

    #[test]
    fn test_usage() {
        assert_eq!(
            shared_zone_literals(zones::ZoneName::Exile, "X"),
            vec![
                Literal::Pos(Atom {
                    rel: datalog::Solver::IN_ZONE,
                    terms: vec![
                        Term::Var("X"),
                        Term::Val(Value::Sym("Exile")),
                        Term::Var("ZE"),
                    ],
                }),
                Literal::Pos(Atom {
                    rel: datalog::Solver::ZONE_NAME,
                    terms: vec![Term::Var("ZE"), Term::Val(Value::Sym("Exile"))],
                }),
            ]
        );
    }
}
