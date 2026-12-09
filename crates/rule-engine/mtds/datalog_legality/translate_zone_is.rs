use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;

use crate::legality;

pub fn translate_zone_is(zone: vocabulary::terms::ZoneName) -> Vec<Literal> {
    vec![Literal::Pos(Atom {
        rel: legality::DatalogLegality::ZONE_NAME,
        terms: vec![
            Term::Var(legality::DatalogLegality::PLAYER_VAR),
            Term::Val(Value::Sym(legality::DatalogLegality::zone_name(zone))),
        ],
    })]
}

#[cfg(test)]
mod tests {
    use crate::legality;
    use crate::zones;

    use super::translate_zone_is;

    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    #[test]
    fn test_usage() {
        assert_eq!(
            translate_zone_is(zones::ZoneName::Battlefield),
            vec![Literal::Pos(Atom {
                rel: legality::DatalogLegality::ZONE_NAME,
                terms: vec![
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                    Term::Val(Value::Sym("Battlefield")),
                ],
            })]
        );
    }
}
