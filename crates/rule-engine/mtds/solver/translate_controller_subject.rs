use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;

use crate::datalog;
use crate::rules;

pub fn translate_controller_subject(
    condition: &rules::Condition,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    id: &rules::ArgId,
    inner: &rules::Condition,
) -> Result<Vec<Literal>, datalog::TranslationError> {
    let entity = if rules::ArgRef::Arg(*id) == *card {
        datalog::Solver::X_VAR
    } else if rules::ArgRef::Arg(*id) == *holder {
        datalog::Solver::Y_VAR
    } else {
        return Err(datalog::TranslationError::Untranslatable(condition.clone()));
    };
    let mut literals = vec![Literal::Pos(Atom {
        rel: datalog::Solver::CONTROLLER,
        terms: vec![
            Term::Var(entity),
            Term::Var(datalog::Solver::CONTROLLER_VAR),
        ],
    })];
    literals.extend(
        datalog::Solver::translate_condition(inner, card, holder, datalog::Solver::CONTROLLER_VAR)
            .map_err(|_| datalog::TranslationError::Untranslatable(condition.clone()))?,
    );
    Ok(literals)
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use crate::datalog;
    use crate::datalog::traits::datalog_event::DatalogEvent;
    use crate::events;
    use crate::keywords;
    use crate::rules;

    use super::translate_controller_subject;

    #[test]
    fn test_usage() {
        let (card, holder) = (events::BecomeTarget::X.arg, events::BecomeTarget::Y.arg);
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
                    rel: datalog::Solver::CONTROLLER,
                    terms: vec![
                        Term::Var(datalog::Solver::X_VAR),
                        Term::Var(datalog::Solver::CONTROLLER_VAR),
                    ],
                }),
                Literal::Pos(Atom {
                    rel: datalog::Solver::CONSIDERED_HAS_KEYWORD,
                    terms: vec![
                        Term::Var(datalog::Solver::CONTROLLER_VAR),
                        Term::Val(Value::Sym(*keywords::flying().id)),
                    ],
                }),
            ])
        );
    }
}
