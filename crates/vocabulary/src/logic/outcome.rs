use atomic_delegate_macros::atomic_delegates;
use derive_more::{Deref, DerefMut};
use std::iter::FromIterator;

use crate::logic;

/// What a rule decided: its [`logic::Action`]s, in the order it wrote them.
///
/// Rules build one per event and collect them (`events.resolve::<Mill>()...collect()`,
/// 701.17a); the engine carries the collected outcome out.
#[derive(
    Debug, Clone, PartialEq, Eq, Default, Deref, DerefMut, serde::Serialize, serde::Deserialize,
)]
pub struct Outcome {
    pub actions: Vec<logic::Action>,
}

impl Outcome {
    /// An outcome that does nothing.
    #[must_use]
    pub const fn nothing() -> Self {
        Self {
            actions: Vec::new(),
        }
    }
}

#[atomic_delegates]
impl FromIterator<Self> for Outcome {
    fn from_iter<T: IntoIterator<Item = Self>>(iter: T) -> Self {}
}

#[rustfmt::skip]
impl Outcome {
    #[must_use]
    pub fn is_empty(&self) -> bool { self.len() == 0 }
}

#[atomic_delegates]
impl Outcome {
    /// This outcome with `other`'s actions after its own.
    #[must_use]
    pub fn plus(self, other: &Self) -> Self {}
}

impl Outcome {
    /// This outcome if `holds`, nothing if it does not (704.5a).
    #[must_use]
    pub fn when(self, holds: bool) -> Self {
        if holds { self } else { Self::default() }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::terms;

    use super::Outcome;
    use crate::logic::Action;

    #[test]
    fn test_usage() {
        let outcome = Outcome::nothing();
        assert!(outcome.is_empty());
        let lost = Outcome {
            actions: vec![Action::LoseGame {
                player: terms::PlayerId(Entity::PLACEHOLDER),
            }],
        };
        assert_eq!(lost.clone().when(true), lost);
        assert!(lost.clone().when(false).is_empty());
        let collected: Outcome = [Outcome::nothing(), lost].into_iter().collect();
        assert_eq!(collected.len(), 1);
        assert!(!collected.is_empty());
    }
}
