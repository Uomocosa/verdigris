use crate::actions;
use crate::datalog;
use frogmyr::Facts;

pub fn legality_pick_candidate_facts(
    answers: &datalog::Answers,
    facts: &mut Facts,
    pick: &actions::PickChoice,
) {
    datalog::Solver::pick_candidate_facts(&answers.rules, facts, pick);
}

// no test_usage necessary
