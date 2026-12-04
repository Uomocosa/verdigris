use crate::logic;
use crate::terms;

pub fn provided(
    subject: logic::Filter,
    definition: impl Into<logic::Definition>,
) -> terms::TriggerEvent {
    terms::TriggerEvent::Provided {
        subject,
        definition: definition.into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::ATTACKS_ALONE;
    use crate::card_text;
    use crate::terms;

    use super::provided;

    #[test]
    fn test_usage() {
        assert_eq!(
            provided(card_text::creature(), ATTACKS_ALONE),
            terms::TriggerEvent::Provided {
                subject: card_text::creature(),
                definition: ATTACKS_ALONE,
            }
        );
    }
}
