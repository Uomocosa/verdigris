use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;

use crate::legality;
use crate::rules;

pub fn translate_trigger_compound(
    condition: &rules::Condition,
    subject: &'static str,
    source: &Term,
    candidate: &Atom,
    holds: &mut Vec<Rule>,
    next_hold: &mut usize,
    viewpoint_is_none: bool,
) -> Result<Atom, legality::TranslationError> {
    use crate::legality::DatalogLegality as L;

    let head_for = |next: &mut usize| {
        let atom = Atom {
            rel: L::holds_name(*next),
            terms: vec![Term::Var(L::SPELL_VAR), Term::Var(L::CASTER_VAR)],
        };
        *next = next.saturating_add(1);
        atom
    };
    match condition {
        rules::Condition::All(children) => {
            let head = head_for(next_hold);
            let mut body = vec![Literal::Pos(candidate.clone())];
            for child_condition in children {
                body.push(Literal::Pos(L::translate_trigger_condition(
                    child_condition,
                    subject,
                    source,
                    candidate,
                    holds,
                    next_hold,
                    viewpoint_is_none,
                )?));
            }
            holds.push(Rule {
                head: head.clone(),
                body,
            });
            Ok(head)
        }
        rules::Condition::Any(children) => {
            let head = head_for(next_hold);
            for child_condition in children {
                let child_head = L::translate_trigger_condition(
                    child_condition,
                    subject,
                    source,
                    candidate,
                    holds,
                    next_hold,
                    viewpoint_is_none,
                )?;
                holds.push(Rule {
                    head: head.clone(),
                    body: vec![Literal::Pos(candidate.clone()), Literal::Pos(child_head)],
                });
            }
            Ok(head)
        }
        rules::Condition::Not(inner) => {
            let head = head_for(next_hold);
            let child_head = L::translate_trigger_condition(
                inner,
                subject,
                source,
                candidate,
                holds,
                next_hold,
                viewpoint_is_none,
            )?;
            holds.push(Rule {
                head: head.clone(),
                body: vec![Literal::Pos(candidate.clone()), Literal::Neg(child_head)],
            });
            Ok(head)
        }
        _ => Err(legality::TranslationError::Untranslatable(
            condition.clone(),
        )),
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

    use super::translate_trigger_compound;

    #[test]
    fn test_usage() {
        use crate::legality::DatalogLegality as L;

        let candidate = Atom {
            rel: L::CAST_TRIGGER_CANDIDATE,
            terms: vec![Term::Var(L::SPELL_VAR), Term::Var(L::CASTER_VAR)],
        };
        let source = Term::Val(Value::Entity(7));
        let condition = rules::Condition::All(vec![rules::card_type(cards::CardType::Instant)]);
        let mut holds = Vec::new();
        let mut next_hold = 0;
        let root = translate_trigger_compound(
            &condition,
            L::SPELL_VAR,
            &source,
            &candidate,
            &mut holds,
            &mut next_hold,
            false,
        )
        .unwrap();
        assert_eq!(root.rel, L::holds_name(0));
        assert_eq!(next_hold, 2);
        assert_eq!(holds.len(), 2);
        let conjunction = holds.iter().find(|rule| rule.head == root).unwrap();
        assert_eq!(conjunction.body[0], Literal::Pos(candidate));
        assert_eq!(conjunction.body.len(), 2);
    }
}
