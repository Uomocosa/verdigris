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
impl Outcome {
    #[must_use]
    pub fn is_empty(&self) -> bool { self.len() == 0 }
}

#[atomic_delegates]
impl Outcome {
    #[must_use]
    pub fn plus(self, other: &Self) -> Self {}
}

#[cfg(test)]
mod tests {
    use crate::sdk::{Action, CardId, Outcome};

    #[test]
    fn test_usage() {
        let outcome = Outcome::nothing();
        assert!(outcome.is_empty());
        let outcome = outcome.plus(&Outcome {
            actions: vec![Action::PutIntoZone {
                card: CardId(1),
                zone: crate::sdk::Destination::Graveyard,
            }],
        });
        assert_eq!(outcome.len(), 1);
        let collected: Outcome = [Outcome::nothing(), outcome].into_iter().collect();
        assert_eq!(collected.len(), 1);
        assert!(!collected.is_empty());
    }
}
