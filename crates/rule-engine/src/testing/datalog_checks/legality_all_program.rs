use crate::datalog;
use crate::rules;
use frogmyr::Program;

pub fn legality_all_program(
    answers: &datalog::Answers,
) -> Result<Program, datalog::TranslationError> {
    datalog::Solver::build_all_program(answers, &rules::ModificationsCache::new(&answers.rules))
}

// no test_usage necessary
