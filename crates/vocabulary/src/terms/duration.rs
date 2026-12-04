/// How long an effect lasts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Duration {
    /// 610.1. A one-shot effect does something just once and doesn’t have a duration. Examples
    /// include dealing damage, destroying a permanent, creating a token, and moving an object
    /// from one zone to another.
    Instant,
    UntilEndOfTurn,
    UntilEndOfCombat,
    WhileSourceOnBattlefield,
}
