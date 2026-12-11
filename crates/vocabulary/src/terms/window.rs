use crate::logic;

/// The time window in which a past event is counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Window {
    ThisTurn,
    ThisCombat,
    /// 702.30a: from the beginning of the controller's most recent [step] that began before the
    /// current [step] of that same kind (the whole game if there was none).
    SinceBeginningOfYourLast(logic::Step),
}
