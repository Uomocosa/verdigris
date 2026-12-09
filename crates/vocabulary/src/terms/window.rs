/// The time window in which a past event is counted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Window {
    ThisTurn,
    ThisCombat,
}
