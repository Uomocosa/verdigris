use std::collections::HashSet;

use bevy::prelude::Component;
use derive_more::Deref;

use crate::terms;

/// 702.112b
///
/// Renowned is a designation that has no rules meaning other than to act as a marker that
/// the renown ability and other spells and abilities can identify. Only permanents can be or become
/// renowned. Once a permanent becomes renowned, it stays renowned until it leaves the battlefield.
/// Renowned is neither an ability nor part of the permanent’s copiable values.
#[derive(Component, Debug, Clone, Default, PartialEq, Eq, Deref)]
pub struct Designations(HashSet<terms::Designation>);

impl Designations {
    #[must_use]
    pub fn contains(&self, designation: terms::Designation) -> bool {
        let Self(held) = self;
        held.contains(&designation)
    }

    pub fn insert(&mut self, designation: terms::Designation) -> bool {
        let Self(held) = self;
        held.insert(designation)
    }

    pub fn remove(&mut self, designation: terms::Designation) -> bool {
        let Self(held) = self;
        held.remove(&designation)
    }
}

#[cfg(test)]
mod tests {
    use crate::RENOWNED;

    use super::Designations;

    #[test]
    fn test_usage() {
        let mut held = Designations::default();
        assert!(!held.contains(RENOWNED));
        assert!(held.insert(RENOWNED));
        assert!(held.contains(RENOWNED));
        assert!(!held.insert(RENOWNED));
        assert!(held.remove(RENOWNED));
        assert!(!held.contains(RENOWNED));
    }
}
