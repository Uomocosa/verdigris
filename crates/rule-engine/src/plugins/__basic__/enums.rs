#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleSchedule {
    Update,
    StateBasedActions,
    SettleEvents,
    TriggerStack,
}

use magic_vocabulary::logic::Step;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleCarry {
    Performed(&'static str),
    StateBased(&'static str),
    AtStepStart(&'static str, Step),
    GameAndEvents(&'static str, &'static str),
    Generic,
}
