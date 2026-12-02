use std::collections::HashMap;

use bevy::prelude::Component;
use derive_more::Deref;

use crate::terms;

/// 122.1.
///
/// A counter is a marker placed on an object or player that modifies its characteristics and/or
/// interacts with a rule, ability, or effect. Counters are not objects and have no characteristics.
/// Notably, a counter is not a token, and a token is not a counter. Counters with the same name or
/// description are interchangeable.
#[derive(Component, Debug, Clone, Default, PartialEq, Eq, Deref)]
pub struct Counters(HashMap<terms::CounterId, u32>);

impl Counters {
    #[must_use]
    pub fn get(&self, kind: terms::CounterId) -> u32 {
        let Self(counts) = self;
        counts.get(&kind).copied().unwrap_or(0)
    }

    pub fn add(&mut self, kind: terms::CounterId, amount: u32) {
        let Self(counts) = self;
        let total = counts.get(&kind).copied().unwrap_or(0).saturating_add(amount);
        counts.insert(kind, total);
    }

    pub fn remove(&mut self, kind: terms::CounterId, amount: u32) {
        let Self(counts) = self;
        let remaining = counts.get(&kind).copied().unwrap_or(0).saturating_sub(amount);
        if remaining == 0 {
            counts.remove(&kind);
        } else {
            counts.insert(kind, remaining);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::POISON;
    use crate::terms;

    use super::Counters;

    #[test]
    fn test_usage() {
        let mut held = Counters::default();
        assert_eq!(held.get(POISON), 0);
        held.add(POISON, 3);
        assert_eq!(held.get(POISON), 3);
        held.remove(POISON, 1);
        assert_eq!(held.get(POISON), 2);
        held.remove(POISON, 5);
        assert_eq!(held.get(POISON), 0);
        assert_eq!(
            3 * POISON,
            terms::CounterAmount {
                count: 3,
                kind: POISON
            }
        );
    }
}
