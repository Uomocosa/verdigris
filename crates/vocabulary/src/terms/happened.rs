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

    /// "how many": the number of matching past events, counted when the effect is applied.
    #[must_use]
    pub fn count(self) -> terms::HappenedCount {
        let Self(pattern) = self;
        terms::HappenedCount {
            pattern,
            before: None,
        }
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

    /// "since the beginning of your last [step]": the controller's most recent [step] of this kind
    /// that began before the current one. (CR 702.30a)
    #[must_use]
    pub fn since_the_beginning_of_your_last(self, step: logic::Step) -> logic::Condition {
        let Self(pattern) = self;
        logic::Condition::Happened(pattern, terms::Window::SinceBeginningOfYourLast(step))
    }
}
