use crate::terms;

pub fn stamp_paid_instance(amount: &mut terms::Amount, id: terms::KeywordId, instance: u32) {
    match amount {
        terms::Amount::PaidAdditionalCost {
            id: paid,
            instance: stamped,
            ..
        } if *paid == id && *stamped != terms::ANY_INSTANCE => {
            *stamped = instance;
        }
        terms::Amount::EnteringChoiceCount {
            id: recorded,
            instance: stamped,
            ..
        } if *recorded == id && *stamped != terms::ANY_INSTANCE => {
            *stamped = instance;
        }
        terms::Amount::Count(filter) => filter.stamp_paid_instance(id, instance),
        terms::Amount::Minus(amount, other) => {
            amount.stamp_paid_instance(id, instance);
            other.stamp_paid_instance(id, instance);
        }
        terms::Amount::Times(_, amount) => amount.stamp_paid_instance(id, instance),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::terms;

    use super::stamp_paid_instance;

    #[test]
    fn test_usage() {
        let id = terms::KeywordId("702.157a/squad");
        let mut amount = terms::Amount::PaidAdditionalCost {
            id,
            instance: 0,
            of: THIS.into(),
        };
        stamp_paid_instance(&mut amount, id, 1);
        assert_eq!(
            amount,
            terms::Amount::PaidAdditionalCost {
                id,
                instance: 1,
                of: THIS.into(),
            }
        );
    }
}
