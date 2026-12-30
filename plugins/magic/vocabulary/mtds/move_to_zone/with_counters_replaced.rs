use crate::events;
use crate::terms;

pub fn with_counters_replaced(
    moved: &events::MoveToZone,
    counters: Vec<terms::CounterAmount>,
) -> events::MoveToZone {
    events::MoveToZone {
        counters,
        ..moved.clone()
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::events;
    use crate::terms;

    use super::with_counters_replaced;

    #[test]
    fn test_usage() {
        let moved = events::MoveToZone {
            exiled_by: None,
            object: Entity::PLACEHOLDER,
            to: Entity::PLACEHOLDER,
            from: None,
            cause: terms::EventId("608.2/resolve"),
            counters: Vec::new(),
            is_entering_tapped: false,
            enters_face: None,
            library_position: None,
            then: None,
        };
        let replaced = with_counters_replaced(
            &moved,
            vec![terms::CounterAmount {
                count: terms::Amount::Fixed(3),
                kind: crate::LOYALTY,
            }],
        );
        assert_eq!(replaced.counters.len(), 1);
        assert_eq!(
            replaced.counters.first().map(|amount| amount.kind),
            Some(crate::LOYALTY)
        );
        assert_eq!(moved.counters, Vec::new());
    }
}
