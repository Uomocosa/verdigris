#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleSchedule {
    Update,
    StateBasedActions,
    SettleEvents,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleCarry {
    Mill,
    StateBased(&'static str),
    Generic,
}
