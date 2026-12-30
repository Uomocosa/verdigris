use crate::logic;
use crate::terms;

/// A past event in a time window (`happened(pattern).within(window)`).
///
/// # Notes
///
/// `.before(..)` (702.40a: “cast before it this turn”) is silently dropped when this
/// becomes a condition (`From<HappenedWithin>`, `of(..)`), and `HappenedCount::is`
/// drops it too; only the amount form (`HappenedCount` into `Amount`, storm) honours
/// it. Fix: offer `.before` only on the amount form.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HappenedWithin {
    pub pattern: logic::EventPattern,
    pub window: terms::Window,
    pub before: Option<terms::ArgRef>,
}

impl HappenedWithin {
    /// "how many": the number of matching past events, counted when the effect is applied.
    #[must_use]
    pub fn count(self) -> terms::HappenedCount {
        let Self {
            pattern,
            window,
            before,
        } = self;
        terms::HappenedCount {
            pattern,
            window,
            before,
        }
    }

    /// Counts only the events that happened before the object `role` names was cast
    /// (702.40a storm: "copy it for each other spell that was cast before it this turn").
    #[must_use]
    pub fn before(mut self, role: impl Into<terms::ArgRef>) -> Self {
        self.before = Some(role.into());
        self
    }

    #[must_use]
    pub fn of(self, who: impl Into<terms::Subject>) -> logic::Condition {
        let Self {
            pattern, window, ..
        } = self;
        logic::Condition::Happened(pattern, window).of(who)
    }
}

impl From<HappenedWithin> for logic::Condition {
    fn from(within: HappenedWithin) -> Self {
        Self::Happened(within.pattern, within.window)
    }
}

#[rustfmt::skip]
impl std::ops::Not for HappenedWithin {
    type Output = logic::Condition;
    fn not(self) -> Self::Output { !logic::Condition::from(self) }
}

#[rustfmt::skip]
impl std::ops::BitAnd<logic::Condition> for HappenedWithin {
    type Output = logic::Condition;
    fn bitand(self, rhs: logic::Condition) -> Self::Output { logic::Condition::from(self) & rhs }
}

#[rustfmt::skip]
impl std::ops::BitOr<logic::Condition> for HappenedWithin {
    type Output = logic::Condition;
    fn bitor(self, rhs: logic::Condition) -> Self::Output { logic::Condition::from(self) | rhs }
}

#[rustfmt::skip]
impl std::ops::BitAnd<Self> for HappenedWithin {
    type Output = logic::Condition;
    fn bitand(self, rhs: Self) -> Self::Output { logic::Condition::from(self) & logic::Condition::from(rhs) }
}

#[rustfmt::skip]
impl std::ops::BitOr<Self> for HappenedWithin {
    type Output = logic::Condition;
    fn bitor(self, rhs: Self) -> Self::Output { logic::Condition::from(self) | logic::Condition::from(rhs) }
}

#[rustfmt::skip]
impl std::ops::BitAnd<HappenedWithin> for logic::Condition {
    type Output = Self;
    fn bitand(self, rhs: HappenedWithin) -> Self { self & Self::from(rhs) }
}

#[rustfmt::skip]
impl std::ops::BitOr<HappenedWithin> for logic::Condition {
    type Output = Self;
    fn bitor(self, rhs: HappenedWithin) -> Self { self | Self::from(rhs) }
}
