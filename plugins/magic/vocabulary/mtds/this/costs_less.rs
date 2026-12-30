use crate::events;
use crate::terms;

pub fn costs_less(_: terms::This, amount: impl Into<terms::CostAmount>) -> terms::Modification {
    terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::event::<events::Cast>(),
        change: terms::Change::CostReduction {
            amount: amount.into(),
        },
    })
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::cost;
    use crate::terms;

    use super::costs_less;

    #[test]
    fn test_usage() {
        assert_eq!(
            costs_less(THIS, cost![1]),
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<crate::events::Cast>(),
                change: terms::Change::CostReduction {
                    amount: terms::CostAmount::from(cost![1]),
                },
            })
        );
    }
}
