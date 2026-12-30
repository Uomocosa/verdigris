use atomic_delegate_macros::atomic_delegates;
use derive_more::{Deref, DerefMut};
use std::iter::FromIterator;

use crate::sdk;

#[derive(Debug, Clone, PartialEq, Eq, Default, Deref, DerefMut)]
pub struct Outcome {
    pub actions: Vec<sdk::Action>,
}

impl Outcome {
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
impl sdk::traits::into_outcome::IntoOutcome for Outcome {
    fn into_outcome(self) -> (Self, Vec<sdk::PendingQuestion>) { (self, Vec::new()) }
}

#[rustfmt::skip]
impl Outcome {
    #[must_use]
    pub fn is_empty(&self) -> bool { self.len() == 0 }
}

#[atomic_delegates]
impl Outcome {
    #[must_use]
    pub fn plus(self, other: &Self) -> Self {}
}

impl Outcome {
    #[must_use]
    pub fn when(self, holds: bool) -> Self {
        if holds { self } else { Self::default() }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::sdk::{Action, Outcome};

    #[test]
    fn test_usage() {
        let outcome = Outcome::nothing();
        assert!(outcome.is_empty());
        let lost = Outcome {
            actions: vec![Action::LoseGame {
                player: players::PlayerId(Entity::PLACEHOLDER),
            }],
        };
        assert_eq!(lost.clone().when(true), lost);
        assert!(lost.clone().when(false).is_empty());
        let collected: Outcome = [Outcome::nothing(), lost].into_iter().collect();
        assert_eq!(collected.len(), 1);
        assert!(!collected.is_empty());
    }
}
