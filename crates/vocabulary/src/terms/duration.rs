/// How long an effect lasts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Duration {
    UntilEndOfTurn,
    UntilEndOfCombat,
    WhileSourceOnBattlefield,
}
