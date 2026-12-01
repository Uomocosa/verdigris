use crate::rules;
use crate::terms::CounterAmount;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Replacement {
    EntersTapped,
    EntersWithCounters(CounterAmount),
    Rule(Box<rules::RuleChange>),
}
