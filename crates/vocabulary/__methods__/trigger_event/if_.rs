use crate::rules;
use crate::terms;

pub const fn if_(event: terms::TriggerEvent, condition: rules::Condition) -> terms::Trigger {
    terms::Trigger {
        event,
        intervening_if: Some(condition),
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::UPKEEP;
    use crate::YOU;
    use crate::rules;

    use super::if_;

    #[test]
    fn test_usage() {
        assert_eq!(
            if_(
                terms::TriggerEvent::BeginningOfStep(UPKEEP, YOU.into()),
                rules::life().of(YOU).is(rules::Value(40).or_more())
            ),
            terms::Trigger {
                event: terms::TriggerEvent::BeginningOfStep(UPKEEP, YOU.into()),
                intervening_if: Some(rules::life().of(YOU).is(rules::Value(40).or_more())),
            }
        );
    }
}
