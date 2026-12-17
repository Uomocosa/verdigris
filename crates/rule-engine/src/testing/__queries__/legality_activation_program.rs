use crate::datalog;
use crate::datalog::traits::datalog_event::DatalogEvent;
use frogmyr::Program;

pub fn legality_activation_program<E: DatalogEvent>(
    answers: &datalog::Answers,
    event: &E,
) -> Result<Program, datalog::TranslationError> {
    let mut program = datalog::Solver::build_program(answers, event)?;
    let _ = datalog::Solver::extend_activation_program(&answers.rules, &mut program, event);
    Ok(program)
}

// no test_usage necessary
