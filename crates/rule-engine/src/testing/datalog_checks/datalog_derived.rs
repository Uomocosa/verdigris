#[cfg(test)]
use crate::datalog;
#[cfg(test)]
use crate::datalog::traits::datalog_event::DatalogEvent;
#[cfg(test)]
use crate::players;
#[cfg(test)]
use crate::rules;
#[cfg(test)]
use frogmyr::Atom;
#[cfg(test)]
use frogmyr::Facts;
#[cfg(test)]
use frogmyr::Program;
#[cfg(test)]
use frogmyr::Value;

#[cfg(test)]
pub fn datalog_derived<E: DatalogEvent>(
    answers: &datalog::Answers,
    event: &E,
    viewer: players::PlayerId,
    condition: &rules::Condition,
) -> Result<(Facts, Atom), datalog::TranslationError> {
    let (card, holder) = (E::X.arg, E::Y.arg);
    let mut candidate_rules = datalog::Solver::candidate_for::<E>();
    let candidate_head = candidate_rules[0].head.clone();
    let mut holds = Vec::new();
    let mut next_hold = 0;
    let root = datalog::Solver::translate_holds(
        &condition.bind(event),
        &card,
        &holder,
        datalog::Solver::X_VAR,
        &candidate_head,
        &mut holds,
        &mut next_hold,
    )?;
    let mut facts = datalog::Solver::project_facts(answers, viewer);
    for id in E::args() {
        let value = match event.arg(*id) {
            Some(rules::ArgValue::Amount(found)) => Some(Value::Int(i64::from(found))),
            Some(rules::ArgValue::Counter(found)) => Some(Value::Sym(*found)),
            Some(rules::ArgValue::Event(found)) => Some(Value::Sym(*found)),
            _ => None,
        };
        if let Some(value) = value {
            let _ = facts.add(
                vocabulary::datalog::constants::EVENT_ARG,
                vec![Value::Sym(**id), value],
            );
        }
    }
    let mut translated = std::mem::take(&mut candidate_rules);
    translated.extend(datalog::Ruleset::considered_rules());
    translated.extend(holds);
    let derived = Program { rules: translated }.evaluate(&facts)?;
    Ok((derived, root))
}

// no test_usage necessary
