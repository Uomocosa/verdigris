#[cfg(test)]
use crate::datalog;
#[cfg(test)]
use crate::datalog::traits::datalog_event::DatalogEvent;
#[cfg(test)]
use crate::rules;
#[cfg(test)]
use frogmyr::Atom;

#[cfg(test)]
pub fn translate_holds_unbound<E: DatalogEvent>(
    condition: &rules::Condition,
) -> Result<Atom, datalog::TranslationError> {
    let (card, holder) = (E::X.arg, E::Y.arg);
    let candidate = datalog::Solver::candidate_for::<E>()[0].head.clone();
    let mut holds = Vec::new();
    let mut next_hold = 0;
    datalog::Solver::translate_holds(
        condition,
        &card,
        &holder,
        datalog::Solver::X_VAR,
        &candidate,
        &mut holds,
        &mut next_hold,
    )
}

// no test_usage necessary
