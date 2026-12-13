use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Term;
use frogmyr::Value;

use crate::events;
use crate::legality;
use crate::rules;

pub fn happened_provided_holds(
    condition: &rules::Condition,
    provided: &vocabulary::terms::ProvidedEvent,
    comparison: &rules::Comparison,
    candidate: &Atom,
    body: &[Literal],
    head: &Atom,
    holds: &mut Vec<Rule>,
) -> Result<Atom, legality::TranslationError> {
    let _ = candidate;
    if *comparison != rules::Comparison::OrMore(1) {
        return Err(legality::TranslationError::Untranslatable(
            condition.clone(),
        ));
    }
    let definition: vocabulary::logic::Definition<vocabulary::logic::NoRoles> =
        vocabulary::logic::Definition::from(provided.definition.clone());
    let event_specs = definition.events();
    if event_specs.is_empty() {
        return Err(legality::TranslationError::Untranslatable(
            condition.clone(),
        ));
    }
    let subject_condition = provided.subject.clone();
    let subject_is_card = match &*subject_condition {
        rules::Condition::Is(rules::ArgRef::SourceOf(_)) => true,
        rules::Condition::Is(rules::ArgRef::Arg(id)) => {
            *id == events::Activate::PERMANENT || *id == events::AbilityContext::SPELL_OR_ABILITY
        }
        _ => false,
    };
    let subject_var: Term = if subject_is_card {
        Term::Var(legality::DatalogLegality::CARD_VAR)
    } else {
        Term::Var("SUBJ")
    };
    let mut first = true;
    let mut first_body = body.to_owned();
    for (event_id, holder) in event_specs {
        let rules::ArgRef::Arg(holder_arg) = holder else {
            return Err(legality::TranslationError::Untranslatable(
                condition.clone(),
            ));
        };
        let subject_arg = match provided.at {
            Some(rules::ArgRef::Arg(at)) => at,
            None => holder_arg,
            Some(_) => {
                return Err(legality::TranslationError::Untranslatable(
                    condition.clone(),
                ));
            }
        };
        let mut rule_body = body.to_owned();
        rule_body.push(Literal::Pos(Atom {
            rel: legality::DatalogLegality::HAPPENED,
            terms: vec![
                Term::Var("T"),
                Term::Var("S"),
                Term::Val(Value::Sym(*event_id)),
                Term::Val(Value::Sym(*subject_arg)),
                subject_var,
            ],
        }));
        if !subject_is_card {
            let checks: Vec<rules::Condition> = match &*subject_condition {
                rules::Condition::All(children) if children.is_empty() => Vec::new(),
                rules::Condition::All(children) => children.clone(),
                single => vec![single.clone()],
            };
            for check in &checks {
                let Some(literals) =
                    legality::DatalogLegality::translate_subject_condition(check, None, "SUBJ")?
                else {
                    return Err(legality::TranslationError::Untranslatable(
                        condition.clone(),
                    ));
                };
                rule_body.extend(literals);
            }
        }
        if first {
            first_body = rule_body;
            first = false;
        } else {
            holds.push(Rule {
                head: head.clone(),
                body: rule_body,
            });
        }
    }
    holds.push(Rule {
        head: head.clone(),
        body: first_body,
    });
    Ok(head.clone())
}

// no test_usage necessary
