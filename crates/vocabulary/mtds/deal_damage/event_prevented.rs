use crate::events;

pub const fn event_prevented(
    event: &events::DealDamage,
    prevented: u32,
) -> Option<events::DealDamage> {
    if prevented == 0 {
        return None;
    }
    Some(events::DealDamage {
        amount: event.amount.saturating_sub(prevented),
        ..*event
    })
}

#[cfg(test)]
mod tests {
    use crate::RESOLUTION_CAUSE;
    use crate::events;

    use super::event_prevented;

    #[test]
    fn test_usage() {
        let event = events::DealDamage {
            source: bevy::prelude::Entity::PLACEHOLDER,
            recipient: bevy::prelude::Entity::PLACEHOLDER,
            amount: 3,
            cause: RESOLUTION_CAUSE,
        };
        assert_eq!(
            event_prevented(&event, 1),
            Some(events::DealDamage { amount: 2, ..event })
        );
        assert_eq!(
            event_prevented(&event, 3),
            Some(events::DealDamage { amount: 0, ..event })
        );
        assert_eq!(event_prevented(&event, 0), None);
    }
}
