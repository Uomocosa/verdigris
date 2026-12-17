use std::collections::BTreeSet;

use crate::datalog;
use crate::events;
use crate::rules;

pub fn build_all_program(
    answers: &rules::Rules,
) -> Result<frogmyr::Program, datalog::TranslationError> {
    if let Some(program) = answers
        .rulesets
        .iter()
        .next()
        .filter(|ruleset| ruleset.revision > 0)
        .map(datalog::Ruleset::program_for_all)
    {
        return Ok(program);
    }
    let mut affected = BTreeSet::new();
    for effect in answers.effects.iter() {
        affected.insert(effect.affected);
    }
    let mut staged = datalog::Ruleset::default();
    for entity in answers.entities.iter() {
        let id = entity.id();
        if answers.definitions.get(id).is_err()
            && !affected.contains(&id)
            && answers.mods(id).is_empty()
        {
            continue;
        }
        staged.compile_source(
            id,
            datalog::Solver::compile_card::<events::Activate>(answers, id)?,
        );
        staged.compile_source(
            id,
            datalog::Solver::compile_card::<events::Play>(answers, id)?,
        );
        staged.compile_source(
            id,
            datalog::Solver::compile_card::<events::Cast>(answers, id)?,
        );
        staged.compile_source(
            id,
            datalog::Solver::compile_card::<events::Attack>(answers, id)?,
        );
        staged.compile_source(
            id,
            datalog::Solver::compile_card::<events::DeclareBlocker>(answers, id)?,
        );
        staged.compile_source(
            id,
            datalog::Solver::compile_card::<events::MoveToZone>(answers, id)?,
        );
    }
    Ok(datalog::Ruleset::program_for_all(&staged))
}

// no test_usage necessary
