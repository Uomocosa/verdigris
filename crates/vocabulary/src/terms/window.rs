use crate::logic;

/// The time window in which a past event is counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Window {
    /// Only events in the current turn.
    ThisTurn,
    /// Only events in the current combat (legacy name; still used by older callers).
    ThisCombat,
    /// Any time ever (no time bound). Used for "once" activation limits (602.5b).
    Ever,
    /// 702.30a: from the beginning of the controller's most recent [step] that began before the
    /// current [step] of that same kind (the whole game if there was none).
    SinceBeginningOfYourLast(logic::Step),
}

/// The current turn ("this turn"): `happened(..).within(THIS_TURN)`.
pub const THIS_TURN: Window = Window::ThisTurn;

/// The current combat ("this combat"): `happened(..).within(THIS_COMBAT)`.
pub const THIS_COMBAT: Window = Window::ThisCombat;
