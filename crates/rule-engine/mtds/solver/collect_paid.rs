use crate::datalog;
use crate::rules;
use crate::stack;

pub fn collect_paid(
    condition: &rules::Condition,
    alternatives: &mut datalog::PaidSet,
    additionals: &mut datalog::PaidSet,
) {
    match condition {
        rules::Condition::All(conditions) | rules::Condition::Any(conditions) => {
            for condition in conditions {
                datalog::Solver::collect_paid(condition, alternatives, additionals);
            }
        }
        rules::Condition::Not(inner) | rules::Condition::Of(_, inner) => {
            datalog::Solver::collect_paid(inner, alternatives, additionals);
        }
        _ => match stack::Paid::of(condition) {
            Some(stack::Paid::Alternative(id, instance)) => {
                if !alternatives.contains(&(id, instance)) {
                    alternatives.push((id, instance));
                }
            }
            Some(stack::Paid::Additional(id, instance))
                if !additionals.contains(&(id, instance)) =>
            {
                additionals.push((id, instance));
            }
            Some(stack::Paid::Additional(..)) | None => {}
        },
    }
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use crate::rules;
    use magic_vocabulary::terms;

    use super::collect_paid;

    #[test]
    fn test_usage() {
        let gift = terms::KeywordId("702.174a/gift");
        let condition = !rules::Condition::PaidAdditionalCost(gift, 0) & rules::Condition::True;
        let mut alternatives = Vec::new();
        let mut additionals = Vec::new();
        collect_paid(&condition, &mut alternatives, &mut additionals);
        assert_eq!(additionals, vec![(gift, 0)]);
        assert_eq!(alternatives, datalog::PaidSet::new());
        let _ = datalog::Solver::collect_paid;
    }
}
