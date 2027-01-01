use crate::logic;

pub fn decrease(counters: logic::ObjectCounters, amount: u32) -> logic::Outcome {
    logic::Outcome {
        actions: vec![logic::Action::Event {
            event: logic::EventById::remove_counters(counters.object, counters.kind, amount),
        }],
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::LOYALTY;
    use crate::logic::{Action, ObjectCounters};

    use super::decrease;

    #[test]
    fn test_usage() {
        let object = Entity::from_bits(3);
        assert_eq!(
            decrease(
                ObjectCounters {
                    object,
                    kind: LOYALTY
                },
                2
            )
            .actions,
            vec![Action::Event {
                event: crate::logic::EventById::remove_counters(object, LOYALTY, 2),
            }]
        );
    }
}
