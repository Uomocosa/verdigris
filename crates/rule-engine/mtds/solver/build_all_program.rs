use std::collections::BTreeSet;

use crate::datalog;
use crate::events;
use crate::rules;

pub fn build_all_program(
    answers: &datalog::Answers,
    modifications: &rules::ModificationsCache<'_, '_, '_>,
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
    for effect in answers.rules.effects.iter() {
        affected.insert(effect.affected);
    }
    let mut staged = datalog::Ruleset::default();
    for entity in answers.rules.entities.iter() {
        let id = entity.id();
        let modifications = modifications.of(id);
        if answers.rules.definitions.get(id).is_err()
            && !affected.contains(&id)
            && modifications.is_empty()
        {
            continue;
        }
        staged.compile_source(
            id,
            datalog::Solver::compile_card::<events::Activate>(&answers.rules, id, &modifications)?,
        );
        staged.compile_source(
            id,
            datalog::Solver::compile_card::<events::Play>(&answers.rules, id, &modifications)?,
        );
        staged.compile_source(
            id,
            datalog::Solver::compile_card::<events::Cast>(&answers.rules, id, &modifications)?,
        );
        staged.compile_source(
            id,
            datalog::Solver::compile_card::<events::Attack>(&answers.rules, id, &modifications)?,
        );
        staged.compile_source(
            id,
            datalog::Solver::compile_card::<events::DeclareBlocker>(
                &answers.rules,
                id,
                &modifications,
            )?,
        );
        staged.compile_source(
            id,
            datalog::Solver::compile_card::<events::MoveToZone>(
                &answers.rules,
                id,
                &modifications,
            )?,
        );
    }
    Ok(datalog::Ruleset::program_for_all(&staged))
}

// no test_usage necessary
