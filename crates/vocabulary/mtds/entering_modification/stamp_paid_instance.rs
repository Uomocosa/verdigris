use crate::terms;

pub fn stamp_paid_instance(
    modification: &mut terms::EnteringModification,
    id: terms::KeywordId,
    instance: u32,
) {
    match modification {
        terms::EnteringModification::EntersWithCounters(counters) => {
            counters.count.stamp_paid_instance(id, instance);
        }
        terms::EnteringModification::InsteadEntersWithCounters(counters) => {
            counters.count.stamp_paid_instance(id, instance);
        }
        terms::EnteringModification::AsEnters { then, .. } => {
            then.stamp_paid_instance(id, instance);
        }
        terms::EnteringModification::Optional {
            modification,
            otherwise,
        } => {
            modification.stamp_paid_instance(id, instance);
            if let Some(effect) = otherwise {
                effect.stamp_paid_instance(id, instance);
            }
        }
        terms::EnteringModification::WithFollowUp {
            modification,
            effect,
        } => {
            modification.stamp_paid_instance(id, instance);
            effect.stamp_paid_instance(id, instance);
        }
        terms::EnteringModification::Declined(Some(effect))
        | terms::EnteringModification::FollowUp(effect) => {
            effect.stamp_paid_instance(id, instance);
        }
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
        let counters = terms::CounterAmount {
            count: terms::Amount::PaidAdditionalCost {
                id,
                instance: 0,
                of: THIS.into(),
            },
            kind: terms::CounterId("122.1/plus-one-plus-one"),
        };
        let mut modification = terms::EnteringModification::EntersWithCounters(counters.clone());
        stamp_paid_instance(&mut modification, id, 1);
        assert_eq!(
            modification,
            terms::EnteringModification::EntersWithCounters(terms::CounterAmount {
                count: terms::Amount::PaidAdditionalCost {
                    id,
                    instance: 1,
                    of: THIS.into(),
                },
                ..counters
            })
        );
    }
}
