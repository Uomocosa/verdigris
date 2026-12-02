use vocabulary::rules::traits::event::Event;

use crate::legality;
use crate::rules;

pub fn candidate_restriction_ids<E: Event>(
    answers: &rules::Rules,
    event: &E,
) -> (Vec<rules::RestrictionId>, bool) {
    let ids = legality::DatalogLegality::restrictions_for::<E>()
        .into_iter()
        .map(|restriction| restriction.id)
        .chain(
            legality::DatalogLegality::holder_changes(answers, event, rules::Target::event::<E>())
                .into_iter()
                .filter_map(|change| match change {
                    rules::Change::Restrict { restriction, .. } => Some(restriction.id),
                    _ => None,
                }),
        )
        .collect();
    (ids, answers.performs(event))
}

// no test_usage necessary
