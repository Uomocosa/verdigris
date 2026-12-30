#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleSchedule {
    Update,
    StateBasedActions,
    SettleEvents,
    TriggerStack,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleCarry {
    Performed(&'static str),
    StateBased(&'static str),
    Generic,
}
