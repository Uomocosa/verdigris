use crate::datalog;
use frogmyr::Program;

pub fn legality_all_program(
    answers: &datalog::Answers,
) -> Result<Program, datalog::TranslationError> {
    datalog::Solver::build_all_program(answers)
}

// no test_usage necessary
