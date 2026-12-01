use crate::rules;
use crate::terms;

pub fn to(deals: terms::DealsDamage, recipient: impl Into<rules::An>) -> terms::TriggerEvent {
    terms::TriggerEvent::DealsDamage {
        combat: *deals,
        to: *recipient.into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::rules;
    use crate::rules::PLAYER;

    use super::to;

    #[test]
    fn test_usage() {
        assert_eq!(
            to(terms::DealsDamage(true), rules::a(PLAYER)),
            terms::TriggerEvent::DealsDamage {
                combat: true,
                to: rules::Players::All,
            }
        );
    }
}
