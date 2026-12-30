use crate::events;
use crate::terms;

pub fn instead_enters_with_counters(
    moved: &events::MoveToZone,
    amount: &terms::CounterAmount,
) -> Option<events::MoveToZone> {
    let terms::Amount::Fixed(count) = amount.count else {
        return None;
    };
    let mut counters: Vec<terms::CounterAmount> =
        moved.counters.iter().filter(|held| held.kind != amount.kind).cloned().collect();
    if count > 0 {
        counters.push(amount.clone());
    }
    Some(events::MoveToZone {
        counters,
        ..moved.clone()
    })
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::LOYALTY;
    use crate::events;
    use crate::terms;

    use super::instead_enters_with_counters;

    #[test]
    fn test_usage() {
        let moved = events::MoveToZone {
            exiled_by: None,
            object: Entity::PLACEHOLDER,
            to: Entity::PLACEHOLDER,
            from: None,
            cause: terms::EventId("test/move"),
            counters: vec![terms::CounterAmount {
                count: terms::Amount::Fixed(5),
                kind: LOYALTY,
            }],
            is_entering_tapped: false,
            enters_face: None,
            library_position: None,
            then: None,
        };
        let replaced = instead_enters_with_counters(
            &moved,
            &terms::CounterAmount {
                count: terms::Amount::Fixed(3),
                kind: LOYALTY,
            },
        );
        assert_eq!(
            replaced.map(|found| found.counters),
            Some(vec![terms::CounterAmount {
                count: terms::Amount::Fixed(3),
                kind: LOYALTY,
            }])
        );
        assert_eq!(
            instead_enters_with_counters(
                &moved,
                &terms::CounterAmount {
                    count: terms::Amount::Fixed(0),
                    kind: LOYALTY,
                },
            )
            .map(|found| found.counters),
            Some(Vec::new())
        );
        assert!(
            instead_enters_with_counters(
                &moved,
                &terms::CounterAmount {
                    count: terms::Amount::ColorsOfManaSpent,
                    kind: LOYALTY,
                },
            )
            .is_none()
        );
    }
}
