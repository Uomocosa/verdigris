use crate::logic;
use crate::terms;

/// "how many": the number of past events matching a pattern, read when the effect is applied
/// (608.2h). Built with `happened(pattern).count()`, then `.this_turn()` gives the `Amount`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HappenedCount {
    pub pattern: logic::EventPattern,
    pub before: Option<terms::ArgRef>,
}

impl HappenedCount {
    /// Counts only the events that happened before the object `role` names was cast
    /// (702.40a storm: "copy it for each other spell that was cast before it this turn").
    #[must_use]
    pub fn before(mut self, role: impl Into<terms::ArgRef>) -> Self {
        self.before = Some(role.into());
        self
    }

    #[must_use]
    pub fn this_turn(self) -> terms::Amount {
        let Self { pattern, before } = self;
        terms::Amount::HappenedCount {
            pattern,
            window: terms::Window::ThisTurn,
            before,
        }
    }
}
