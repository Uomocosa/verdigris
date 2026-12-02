use crate::logic;
use crate::terms;

pub const fn provided(event: terms::TriggerEvent, condition: logic::Condition) -> terms::Trigger {
    terms::Trigger {
        event,
        provided: Some(condition),
        intervening_if: None,
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use super::provided;

    #[test]
    fn test_usage() {
        let alone = card_text::count(card_text::attacking() & card_text::creature())
            .is(card_text::exactly(1));
        assert_eq!(
            provided(terms::TriggerEvent::Attacks, alone.clone()),
            terms::Trigger {
                event: terms::TriggerEvent::Attacks,
                provided: Some(alone),
                intervening_if: None,
            }
        );
    }
}
