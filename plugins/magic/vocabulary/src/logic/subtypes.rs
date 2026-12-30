use atomic_delegate_macros::atomic_delegates;

use crate::CREATURE_TYPES;
use crate::terms;

/// 205.3m, 604.3: the subtypes an object has, plus whether a CDA makes it every creature type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subtypes {
    pub listed: Vec<terms::SubtypeId>,
    pub is_every_creature_type: bool,
}

#[atomic_delegates]
impl Subtypes {
    /// 205.3m: the printed subtype, or a creature type added by 702.73a.
    #[must_use]
    pub fn contains(&self, subtype: terms::SubtypeId) -> bool {}
}

impl Subtypes {
    /// No subtypes, and no ability making the object every creature type.
    pub const EMPTY: Self = Self {
        listed: Vec::new(),
        is_every_creature_type: false,
    };

    /// Every subtype a fact or filter needs; an every-creature-type CDA never repeats a printed
    /// one.
    pub fn iter_known(&self) -> impl Iterator<Item = terms::SubtypeId> + '_ {
        let every =
            self.is_every_creature_type.then_some(CREATURE_TYPES).into_iter().flatten().copied();
        self.listed.iter().copied().chain(every.filter(|subtype| !self.listed.contains(subtype)))
    }
}

impl From<Vec<terms::SubtypeId>> for Subtypes {
    fn from(listed: Vec<terms::SubtypeId>) -> Self {
        Self {
            listed,
            is_every_creature_type: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::constants::{SLIVER, WALL};

    use super::Subtypes;

    #[test]
    fn test_usage() {
        let listed = Subtypes::from(vec![SLIVER]);
        assert!(listed.contains(SLIVER));
        assert!(!listed.contains(WALL));

        let every = Subtypes {
            listed: vec![SLIVER],
            is_every_creature_type: true,
        };
        assert!(every.contains(SLIVER));
        assert!(every.contains(WALL));
        assert_eq!(
            every.iter_known().filter(|subtype| *subtype == SLIVER).count(),
            1
        );
    }
}
