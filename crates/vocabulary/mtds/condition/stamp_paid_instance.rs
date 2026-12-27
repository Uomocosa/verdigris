use crate::logic;
use crate::terms;

pub fn stamp_paid_instance(condition: &mut logic::Condition, id: terms::KeywordId, instance: u32) {
    match condition {
        logic::Condition::PaidAdditionalCost(paid, stamped)
        | logic::Condition::PaidAlternativeCost(paid, stamped)
            if *paid == id && *stamped != terms::ANY_INSTANCE =>
        {
            *stamped = instance;
        }
        logic::Condition::CausedBy(cause) if cause.is_empty() => {
            *cause = terms::EventId(*id);
        }
        logic::Condition::Of(_, inner)
        | logic::Condition::Each(_, inner)
        | logic::Condition::AnyPlayer(_, inner)
        | logic::Condition::Not(inner)
        | logic::Condition::Bracketed(inner)
        | logic::Condition::CountOf(inner, _) => inner.stamp_paid_instance(id, instance),
        logic::Condition::All(conditions) | logic::Condition::Any(conditions) => {
            for condition in conditions {
                condition.stamp_paid_instance(id, instance);
            }
        }
        logic::Condition::EachAssigned(filter, _) => filter.stamp_paid_instance(id, instance),
        logic::Condition::ControlledByTarget(target) => target.stamp_paid_instance(id, instance),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::stamp_paid_instance;

    #[test]
    fn test_usage() {
        let id = terms::KeywordId("702.157a/squad");
        let mut condition = logic::Condition::PaidAdditionalCost(id, 0)
            | logic::Condition::PaidAlternativeCost(terms::KeywordId("702.33a/kicker"), 0);
        stamp_paid_instance(&mut condition, id, 1);
        assert_eq!(
            condition,
            logic::Condition::PaidAdditionalCost(id, 1)
                | logic::Condition::PaidAlternativeCost(terms::KeywordId("702.33a/kicker"), 0)
        );
    }
}
