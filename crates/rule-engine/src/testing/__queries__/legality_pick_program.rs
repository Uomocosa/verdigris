use crate::actions;
use crate::datalog;
use frogmyr::Program;

pub fn legality_pick_program(
    answers: &datalog::Answers,
    pick: &actions::PickChoice,
) -> Result<Program, datalog::TranslationError> {
    datalog::Solver::build_pick_program(&answers.rules, pick)
}

// no test_usage necessary
