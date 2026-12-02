use crate::logic;
use crate::terms;

pub const fn if_(event: terms::TriggerEvent, condition: logic::Condition) -> terms::Trigger {
    terms::Trigger {
        event,
        provided: None,
        intervening_if: Some(condition),
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use crate::UPKEEP;
    use crate::YOU;

    use super::if_;

    #[test]
    fn test_usage() {
        assert_eq!(
            if_(
                terms::TriggerEvent::BeginningOfStep(UPKEEP, YOU.into()),
                card_text::life().of(YOU).is(terms::Value(40).or_more())
            ),
            terms::Trigger {
                event: terms::TriggerEvent::BeginningOfStep(UPKEEP, YOU.into()),
                provided: None,
                intervening_if: Some(card_text::life().of(YOU).is(terms::Value(40).or_more())),
            }
        );
    }
}
