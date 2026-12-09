use crate::logic;
use crate::terms;
use derive_more::Deref;

/// A past event that a condition looks for.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct Happened(pub logic::EventPattern);

impl Happened {
    #[must_use]
    pub fn at(mut self, role: impl Into<terms::ArgRef>) -> Self {
        let Self(pattern) = &mut self;
        if let logic::EventPattern::Provided(provided) = pattern {
            provided.at = Some(role.into());
        }
        self
    }

    #[must_use]
    pub fn this_turn(self) -> logic::Condition {
        let Self(pattern) = self;
        logic::Condition::Happened(pattern, terms::Window::ThisTurn)
    }

    #[must_use]
    pub fn this_combat(self) -> logic::Condition {
        let Self(pattern) = self;
        logic::Condition::Happened(pattern, terms::Window::ThisCombat)
    }
}
