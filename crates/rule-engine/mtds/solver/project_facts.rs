use crate::players;
use frogmyr::Facts;

use crate::datalog;
use crate::rules;

pub fn project_facts(answers: &datalog::Answers, viewer: players::PlayerId) -> Facts {
    let modifications = rules::ModificationsCache::new(&answers.rules);
    datalog::Solver::project_facts_with(answers, viewer, &modifications)
}

// no test_usage necessary
