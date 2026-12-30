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

    /// The past event in a time window: `happened(..).within(THIS_TURN)`.
    #[must_use]
    pub fn within(self, window: terms::Window) -> terms::HappenedWithin {
        let Self(pattern) = self;
        terms::HappenedWithin {
            pattern,
            window,
            before: None,
        }
    }

    /// Exactly `.within(THIS_TURN)`, same data.
    #[must_use]
    pub fn this_turn(self) -> terms::HappenedWithin {
        let Self(pattern) = self;
        terms::HappenedWithin {
            pattern,
            window: terms::THIS_TURN,
            before: None,
        }
    }

    /// Exactly `.within(THIS_COMBAT)`, same data.
    #[must_use]
    pub fn this_combat(self) -> terms::HappenedWithin {
        let Self(pattern) = self;
        terms::HappenedWithin {
            pattern,
            window: terms::THIS_COMBAT,
            before: None,
        }
    }

    /// "since the beginning of your last [step]": the controller's most recent [step] of this kind
    /// that began before the current one. (CR 702.30a)
    #[must_use]
    pub fn since_the_beginning_of_your_last(self, step: logic::Step) -> terms::HappenedWithin {
        let Self(pattern) = self;
        terms::HappenedWithin {
            pattern,
            window: terms::Window::SinceBeginningOfYourLast(step),
            before: None,
        }
    }
}
