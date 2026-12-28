#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    Play,
    Activate,
    Attack,
    DealDamage,
    MoveToZone,
    AssignCombatDamage,
    AbilityContext,
}
