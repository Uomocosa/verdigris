use frogmyr::Atom;
use frogmyr::CmpOp;
use frogmyr::Literal;
use frogmyr::Term;

use crate::legality;
use crate::rules;

pub fn trigger_controlled_by_literals(
    condition: &rules::Condition,
    set: rules::Players,
    subject: &'static str,
    source: &Term,
) -> Result<Vec<Literal>, legality::TranslationError> {
    use crate::legality::DatalogLegality as L;

    let pos = |rel: frogmyr::Rel, terms: Vec<Term>| Literal::Pos(Atom { rel, terms });
    let you = Term::Var(L::SOURCE_CONTROLLER_VAR);
    let by_source = pos(L::CONTROLLER, vec![*source, you]);
    let subject_term = Term::Var(subject);
    match set {
        rules::Players::You if subject == L::CASTER_VAR => {
            Ok(vec![Literal::Cmp(subject_term, CmpOp::Eq, you), by_source])
        }
        rules::Players::You => Ok(vec![pos(L::CONTROLLER, vec![subject_term, you]), by_source]),
        rules::Players::Opponents if subject == L::CASTER_VAR => {
            Ok(vec![pos(L::OPPONENT, vec![you, subject_term]), by_source])
        }
        rules::Players::Opponents => Ok(vec![
            pos(L::CONTROLLER, vec![subject_term, Term::Var("W")]),
            pos(L::CONTROLLER, vec![*source, you]),
            pos(L::OPPONENT, vec![you, Term::Var("W")]),
            pos(L::PLAYER_FACT, vec![Term::Var("W")]),
        ]),
        rules::Players::All => Err(legality::TranslationError::Untranslatable(
            condition.clone(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use crate::legality;
    use crate::rules;

    use super::trigger_controlled_by_literals;

    #[test]
    fn test_usage() {
        use crate::legality::DatalogLegality as L;

        let source = Term::Val(Value::Entity(Entity::PLACEHOLDER.to_bits()));
        let condition = rules::Condition::ControlledBy(rules::Players::You);
        assert_eq!(
            trigger_controlled_by_literals(&condition, rules::Players::You, L::SPELL_VAR, &source),
            Ok(vec![
                Literal::Pos(Atom {
                    rel: L::CONTROLLER,
                    terms: vec![Term::Var(L::SPELL_VAR), Term::Var(L::SOURCE_CONTROLLER_VAR)],
                }),
                Literal::Pos(Atom {
                    rel: L::CONTROLLER,
                    terms: vec![source, Term::Var(L::SOURCE_CONTROLLER_VAR)],
                }),
            ])
        );
        assert_eq!(
            trigger_controlled_by_literals(
                &condition,
                rules::Players::Opponents,
                L::CASTER_VAR,
                &source
            ),
            Ok(vec![
                Literal::Pos(Atom {
                    rel: L::OPPONENT,
                    terms: vec![
                        Term::Var(L::SOURCE_CONTROLLER_VAR),
                        Term::Var(L::CASTER_VAR)
                    ],
                }),
                Literal::Pos(Atom {
                    rel: L::CONTROLLER,
                    terms: vec![source, Term::Var(L::SOURCE_CONTROLLER_VAR)],
                }),
            ])
        );
        assert_eq!(
            trigger_controlled_by_literals(&condition, rules::Players::All, L::SPELL_VAR, &source),
            Err(legality::TranslationError::Untranslatable(
                condition.clone()
            ))
        );
    }
}
