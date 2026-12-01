use crate::terms;

pub fn to(deals: terms::DealsDamage, recipient: impl Into<terms::An>) -> terms::TriggerEvent {
    terms::TriggerEvent::DealsDamage {
        combat: *deals,
        to: *recipient.into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::PLAYER;
    use crate::card_text;
    use crate::logic;

    use crate::terms;

    use super::to;

    #[test]
    fn test_usage() {
        assert_eq!(
            to(terms::DealsDamage(true), card_text::a(PLAYER)),
            terms::TriggerEvent::DealsDamage {
                combat: true,
                to: logic::Players::All,
            }
        );
    }
}
