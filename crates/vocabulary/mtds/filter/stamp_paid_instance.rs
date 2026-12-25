use crate::logic;
use crate::terms;

pub fn stamp_paid_instance(filter: &mut logic::Filter, id: terms::KeywordId, instance: u32) {
    let mut condition = (**filter).clone();
    condition.stamp_paid_instance(id, instance);
    *filter = logic::Filter::from(condition);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::stamp_paid_instance;

    #[test]
    fn test_usage() {
        let id = terms::KeywordId("702.157a/squad");
        let mut filter = logic::Filter::from_condition(logic::Condition::PaidAdditionalCost(id, 0));
        stamp_paid_instance(&mut filter, id, 1);
        assert_eq!(
            filter,
            logic::Filter::from_condition(logic::Condition::PaidAdditionalCost(id, 1))
        );
    }
}
