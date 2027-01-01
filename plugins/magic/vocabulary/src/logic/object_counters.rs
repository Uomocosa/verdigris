use atomic_delegate_macros::atomic_delegates;

use bevy::prelude::Entity;

use crate::logic;
use crate::terms;

/// One object's counters of one kind, as a number a rule can change (122.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectCounters {
    pub object: Entity,
    pub kind: terms::CounterId,
}

#[atomic_delegates]
impl ObjectCounters {
    /// Decrease this object's counters of this kind by `amount` (122.3): the engine
    /// carries it out as an `Attempt<RemoveCounters>`.
    #[must_use]
    pub fn decrease(self, amount: u32) -> logic::Outcome {}
}

/// An object whose counters a rule can name: `recipient.counters(LOYALTY)`.
pub trait HasCounters {
    fn counters(self, kind: terms::CounterId) -> ObjectCounters;
}

impl HasCounters for Entity {
    fn counters(self, kind: terms::CounterId) -> ObjectCounters {
        ObjectCounters { object: self, kind }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::LOYALTY;
    use crate::logic::{Action, HasCounters, ObjectCounters};

    use super::ObjectCounters as CountersOf;

    #[test]
    fn test_usage() {
        let object = Entity::from_bits(3);
        assert_eq!(
            object.counters(LOYALTY),
            CountersOf {
                object,
                kind: LOYALTY
            }
        );
        assert_eq!(
            CountersOf {
                object,
                kind: LOYALTY
            }
            .decrease(2)
            .actions,
            vec![Action::Event {
                event: crate::logic::EventById::remove_counters(object, LOYALTY, 2),
            }]
        );
        let _: ObjectCounters = CountersOf {
            object,
            kind: LOYALTY,
        };
    }
}
