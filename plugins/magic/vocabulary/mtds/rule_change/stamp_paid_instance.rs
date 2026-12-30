use crate::terms;

pub fn stamp_paid_instance(change: &mut terms::RuleChange, id: terms::KeywordId, instance: u32) {
    match &mut change.change {
        terms::Change::Allow { when, .. }
        | terms::Change::Skip { when }
        | terms::Change::Perform { when } => when.stamp_paid_instance(id, instance),
        terms::Change::Restrict { restriction, .. } => {
            restriction.condition.stamp_paid_instance(id, instance);
        }
        terms::Change::CostIncrease { amount } | terms::Change::CostReduction { amount } => {
            if let Some(terms::Count::Matching(filter)) = &mut amount.per {
                filter.stamp_paid_instance(id, instance);
            }
            if let Some(paid_with) = &mut amount.paid_with
                && paid_with.paid_with.id == id
            {
                paid_with.paid_with.instance = instance;
            }
        }
        terms::Change::Instead { when, then, .. } | terms::Change::Hook { when, then, .. } => {
            when.stamp_paid_instance(id, instance);
            let terms::Then::Effects(effects) = then;
            for effect in effects {
                effect.stamp_paid_instance(id, instance);
            }
        }
        terms::Change::Prevent { when, amount, .. } => {
            when.stamp_paid_instance(id, instance);
            amount.stamp_paid_instance(id, instance);
        }
        terms::Change::Modify {
            when, modification, ..
        } => {
            when.stamp_paid_instance(id, instance);
            modification.stamp_paid_instance(id, instance);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::logic;
    use crate::terms;

    use super::stamp_paid_instance;

    #[test]
    fn test_usage() {
        let id = terms::KeywordId("702.157a/squad");
        let mut change = terms::RuleChange {
            target: terms::Target::Value(terms::RuleId("test/value")),
            change: terms::Change::Allow {
                holder: THIS.into(),
                when: logic::Condition::PaidAdditionalCost(id, 0),
            },
        };
        stamp_paid_instance(&mut change, id, 1);
        assert_eq!(
            change,
            terms::RuleChange {
                target: terms::Target::Value(terms::RuleId("test/value")),
                change: terms::Change::Allow {
                    holder: THIS.into(),
                    when: logic::Condition::PaidAdditionalCost(id, 1),
                },
            }
        );
    }
}
