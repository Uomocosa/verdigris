use magic_vocabulary::logic::event::Event;

use crate::datalog;
use crate::rules;

pub fn candidate_restriction_ids<E: Event>(
    answers: &rules::Rules,
    modifications: &rules::ModificationsCache<'_, '_, '_>,
    event: &E,
) -> (Vec<rules::RestrictionId>, bool) {
    let ids = rules::Rules::base_restrictions::<E>()
        .into_iter()
        .map(|restriction| restriction.id)
        .chain(
            datalog::Solver::holder_changes(
                answers,
                modifications,
                event,
                rules::Target::event::<E>(),
            )
            .into_iter()
            .filter_map(|change| match change {
                rules::Change::Restrict { restriction, .. } => Some(restriction.id),
                _ => None,
            }),
        )
        .collect();
    (
        ids,
        answers.performs_with_modifications(event, modifications),
    )
}

// no test_usage necessary
