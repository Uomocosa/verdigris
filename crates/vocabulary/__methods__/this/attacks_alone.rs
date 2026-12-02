use crate::card_text;
use crate::terms;

pub fn attacks_alone(this: terms::This) -> terms::Trigger {
    this.attacks().provided(
        card_text::count(card_text::attacking() & card_text::creature()).is(card_text::exactly(1)),
    )
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::card_text;
    use crate::terms;

    use super::attacks_alone;

    #[test]
    fn test_usage() {
        assert_eq!(
            attacks_alone(THIS),
            terms::Trigger {
                event: terms::TriggerEvent::Attacks,
                provided: Some(
                    card_text::count(card_text::attacking() & card_text::creature())
                        .is(card_text::exactly(1))
                ),
                intervening_if: None,
            }
        );
    }
}
