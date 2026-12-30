use magic_vocabulary::terms;

use crate::datalog;
use crate::effects;

pub fn paid_assignments(
    requirements: &[effects::Target],
    base_alternative: Option<(terms::KeywordId, u32)>,
) -> datalog::PaidAssignments {
    let mut alternatives: datalog::PaidSet = Vec::new();
    let mut additionals: datalog::PaidSet = Vec::new();
    for requirement in requirements {
        if let Some(when) = &requirement.when {
            datalog::Solver::collect_paid(when, &mut alternatives, &mut additionals);
        }
    }
    let mut alternative_options: Vec<Option<(terms::KeywordId, u32)>> = vec![base_alternative];
    for alternative in &alternatives {
        let option = Some(*alternative);
        if !alternative_options.contains(&option) {
            alternative_options.push(option);
        }
    }
    if !alternatives.is_empty() && !alternative_options.contains(&None) {
        alternative_options.push(None);
    }
    let mut additional_options: Vec<datalog::PaidSet> = vec![Vec::new()];
    if additionals.len() <= 4 {
        for mask in 1..(1usize << additionals.len()) {
            additional_options.push(
                additionals
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| mask & (1 << index) != 0)
                    .map(|(_, paid)| *paid)
                    .collect(),
            );
        }
    } else {
        additional_options.push(additionals.clone());
        for paid in &additionals {
            additional_options.push(vec![*paid]);
        }
    }
    let mut assignments: datalog::PaidAssignments = Vec::new();
    for alternative in &alternative_options {
        for additional in &additional_options {
            let assignment = (*alternative, additional.clone());
            if !assignments.contains(&assignment) {
                assignments.push(assignment);
            }
        }
    }
    assignments
}

#[cfg(test)]
mod tests {
    use crate::creature;
    use crate::datalog;
    use crate::effects;
    use crate::rules;
    use magic_vocabulary::terms;

    use super::paid_assignments;

    #[test]
    fn test_usage() {
        assert_eq!(paid_assignments(&[], None), vec![(None, Vec::new())]);
        let gift = terms::KeywordId("702.174a/gift");
        let target =
            effects::target(1, creature()).only_if(rules::Condition::PaidAdditionalCost(gift, 0));
        let assignments = paid_assignments(&[target], None);
        assert!(assignments.contains(&(None, Vec::new())));
        assert!(assignments.contains(&(None, vec![(gift, 0)])));
        let _ = datalog::Solver::paid_assignments;
    }
}
