use crate::logic;
use crate::terms;

/// "how many": the number of past events matching a pattern in a window, counted when the
/// effect is applied (608.2h). Built with `happened(pattern).within(window).count()`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HappenedCount {
    pub pattern: logic::EventPattern,
    pub window: terms::Window,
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

    /// "how many times": the count compared, as in “cast another spell this turn” (702.117a:
    /// a count of at least 2, this spell's own cast included).
    #[must_use]
    pub fn is(self, comparison: logic::Comparison) -> logic::Condition {
        let Self {
            pattern, window, ..
        } = self;
        logic::Condition::Happened(
            logic::EventPattern::Count {
                of: Box::new(pattern),
                comparison,
            },
            window,
        )
    }
}

impl From<terms::HappenedCount> for terms::Amount {
    fn from(count: terms::HappenedCount) -> Self {
        let terms::HappenedCount {
            pattern,
            window,
            before,
        } = count;
        Self::HappenedCount {
            pattern,
            window,
            before,
        }
    }
}
