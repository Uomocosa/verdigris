use crate::datalog;
use frogmyr::Program;

pub fn legality_card_cost_changes(
    answers: &datalog::Answers,
) -> Result<Program, datalog::TranslationError> {
    let mut compiled = Vec::new();
    for entity in answers.rules.entities.iter() {
        let entity_id = entity.id();
        if answers.rules.definitions.get(entity_id).is_err() {
            continue;
        }
        compiled.extend(datalog::Solver::compile_card_cost_changes(
            &answers.rules,
            entity_id,
        )?);
    }
    compiled.extend(datalog::Ruleset::considered_rules());
    Ok(Program { rules: compiled }.canonical())
}

// no test_usage necessary
