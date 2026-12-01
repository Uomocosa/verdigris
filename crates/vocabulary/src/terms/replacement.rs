use crate::terms;
use crate::terms::CounterAmount;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Replacement {
    EntersTapped,
    EntersWithCounters(CounterAmount),
    Rule(Box<terms::RuleChange>),
}
