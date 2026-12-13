use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;

use crate::legality;
use crate::rules;

pub fn translate_trigger_condition(
    condition: &rules::Condition,
    subject: &'static str,
    source: &Term,
    candidate: &Atom,
    holds: &mut Vec<Rule>,
    next_hold: &mut usize,
    viewpoint_is_none: bool,
) -> Result<Atom, legality::TranslationError> {
    use crate::legality::DatalogLegality as L;

    let untranslatable = || legality::TranslationError::Untranslatable(condition.clone());
    match condition {
        rules::Condition::All(_) | rules::Condition::Any(_) | rules::Condition::Not(_) => {
            L::translate_trigger_compound(
                condition,
                subject,
                source,
                candidate,
                holds,
                next_hold,
                viewpoint_is_none,
            )
        }
        rules::Condition::Of(reference, inner) => L::trigger_of_subject(reference).map_or_else(
            || Err(untranslatable()),
            |inner_subject| {
                L::translate_trigger_condition(
                    inner,
                    inner_subject,
                    source,
                    candidate,
                    holds,
                    next_hold,
                    viewpoint_is_none,
                )
            },
        ),
        rules::Condition::Spell if !viewpoint_is_none => Ok(L::trigger_leaf(
            candidate,
            holds,
            next_hold,
            vec![Literal::Pos(Atom {
                rel: L::ON_STACK,
                terms: vec![Term::Var(subject)],
            })],
        )),
        rules::Condition::ControlledBy(set) if !viewpoint_is_none => {
            let literals = L::trigger_controlled_by_literals(condition, *set, subject, source)?;
            Ok(L::trigger_leaf(candidate, holds, next_hold, literals))
        }
        rules::Condition::EventIs(id, holder) => {
            if L::trigger_event_is_matches(id, holder, subject) {
                Ok(L::trigger_leaf(candidate, holds, next_hold, Vec::new()))
            } else {
                Err(untranslatable())
            }
        }
        rules::Condition::True => Ok(L::trigger_leaf(candidate, holds, next_hold, Vec::new())),
        rules::Condition::StepIs(step) => Ok(L::trigger_leaf(
            candidate,
            holds,
            next_hold,
            L::step_literal(*step),
        )),
        rules::Condition::Defines(_) => Err(untranslatable()),
        _ => {
            if viewpoint_is_none {
                return Err(untranslatable());
            }
            let literals = L::translate_trigger_atom(condition, subject)?;
            Ok(L::trigger_leaf(candidate, holds, next_hold, literals))
        }
    }
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;

    use crate::cards;
    use crate::rules;

    use super::translate_trigger_condition;

    #[test]
    fn test_usage() {
        use crate::legality::DatalogLegality as L;

        let candidate = Atom {
            rel: L::CAST_TRIGGER_CANDIDATE,
            terms: vec![Term::Var(L::SPELL_VAR), Term::Var(L::CASTER_VAR)],
        };
        let source = Term::Val(Value::Entity(7));
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let root = translate_trigger_condition(
            &rules::card_type(cards::CardType::Instant),
            L::SPELL_VAR,
            &source,
            &candidate,
            &mut holds,
            &mut next_hold,
            false,
        )
        .unwrap();
        assert_eq!(root.rel, L::holds_name(0));
        assert_eq!(
            holds,
            vec![frogmyr::Rule {
                head: root,
                body: vec![
                    Literal::Pos(candidate),
                    Literal::Pos(Atom {
                        rel: L::CARD_TYPE,
                        terms: vec![Term::Var(L::SPELL_VAR), Term::Val(Value::Sym("Instant")),],
                    }),
                ],
            }]
        );
    }
}
