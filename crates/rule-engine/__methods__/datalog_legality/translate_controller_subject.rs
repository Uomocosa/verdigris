use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;

use crate::legality;
use crate::rules;

pub fn translate_controller_subject(
    condition: &rules::Condition,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    id: &rules::ArgId,
    inner: &rules::Condition,
) -> Result<Vec<Literal>, legality::TranslationError> {
    let entity = if rules::ArgRef::Arg(*id) == *card {
        legality::DatalogLegality::CARD_VAR
    } else if rules::ArgRef::Arg(*id) == *holder {
        legality::DatalogLegality::PLAYER_VAR
    } else {
        return Err(legality::TranslationError::Untranslatable(
            condition.clone(),
        ));
    };
    let mut literals = vec![Literal::Pos(Atom {
        rel: legality::DatalogLegality::CONTROLLER,
        terms: vec![
            Term::Var(entity),
            Term::Var(legality::DatalogLegality::CONTROLLER_VAR),
        ],
    })];
    literals.extend(
        legality::DatalogLegality::translate_condition(
            inner,
            card,
            holder,
            legality::DatalogLegality::CONTROLLER_VAR,
        )
        .map_err(|_| legality::TranslationError::Untranslatable(condition.clone()))?,
    );
    Ok(literals)
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use crate::events;
    use crate::keywords;
    use crate::legality;
    use crate::rules;

    use super::translate_controller_subject;

    #[test]
    fn test_usage() {
        let card = rules::ArgRef::Arg(events::BecomeTarget::TARGET);
        let holder = rules::ArgRef::Arg(events::BecomeTarget::SPELL_OR_ABILITY);
        let inner = rules::has_keyword(keywords::flying().id);
        let condition = inner.clone().of(events::BecomeTarget::TARGET.controller());
        assert_eq!(
            translate_controller_subject(
                &condition,
                &card,
                &holder,
                &events::BecomeTarget::TARGET,
                &inner,
            ),
            Ok(vec![
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::CONTROLLER,
                    terms: vec![
                        Term::Var(legality::DatalogLegality::CARD_VAR),
                        Term::Var(legality::DatalogLegality::CONTROLLER_VAR),
                    ],
                }),
                Literal::Pos(Atom {
                    rel: legality::DatalogLegality::HAS_KEYWORD,
                    terms: vec![
                        Term::Var(legality::DatalogLegality::CONTROLLER_VAR),
                        Term::Val(Value::Sym(*keywords::flying().id)),
                    ],
                }),
            ])
        );
    }
}
