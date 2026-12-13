use frogmyr::Atom;
use frogmyr::CmpOp;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;

use crate::events;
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
        rules::Condition::CountOf(filter, comparison) if !viewpoint_is_none => {
            L::translate_trigger_count(filter, comparison, candidate, holds, next_hold)
        }
        rules::Condition::Is(rules::ArgRef::SourceOf(id))
            if !viewpoint_is_none && *id == events::AbilityContext::SPELL_OR_ABILITY =>
        {
            Ok(L::trigger_leaf(
                candidate,
                holds,
                next_hold,
                vec![Literal::Cmp(Term::Var(subject), CmpOp::Eq, *source)],
            ))
        }
        rules::Condition::Defines(named) => {
            let default = (named.default)();
            let default_condition: &rules::Condition = &default;
            L::translate_trigger_condition(
                default_condition,
                subject,
                source,
                candidate,
                holds,
                next_hold,
                viewpoint_is_none,
            )
        }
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
    use crate::events;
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
        let attack_candidate = Atom {
            rel: L::ATTACK_TRIGGER_CANDIDATE,
            terms: vec![
                Term::Var(L::ATTACKER_VAR),
                Term::Var(L::ATTACKED_PLAYER_VAR),
            ],
        };
        let this = rules::Condition::Is(rules::ArgRef::SourceOf(
            events::AbilityContext::SPELL_OR_ABILITY,
        ));
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let root = translate_trigger_condition(
            &this,
            L::ATTACKER_VAR,
            &source,
            &attack_candidate,
            &mut holds,
            &mut next_hold,
            false,
        )
        .unwrap();
        assert_eq!(root.terms, attack_candidate.terms);
        assert_eq!(
            holds,
            vec![frogmyr::Rule {
                head: root,
                body: vec![
                    Literal::Pos(attack_candidate.clone()),
                    Literal::Cmp(Term::Var(L::ATTACKER_VAR), frogmyr::CmpOp::Eq, source),
                ],
            }]
        );
        let attack: rules::Condition = vocabulary::ATTACK.into();
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let root = translate_trigger_condition(
            &attack,
            L::ATTACKER_VAR,
            &source,
            &attack_candidate,
            &mut holds,
            &mut next_hold,
            false,
        )
        .unwrap();
        assert_eq!(root.terms, attack_candidate.terms);
        assert_eq!(
            holds,
            vec![frogmyr::Rule {
                head: root,
                body: vec![Literal::Pos(attack_candidate)],
            }]
        );
    }
}
