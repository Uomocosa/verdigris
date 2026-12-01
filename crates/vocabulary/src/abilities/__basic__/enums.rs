use crate::rules;
use crate::terms;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Replacement {
    EntersTapped,
    EntersWithCounters(terms::CounterAmount),
    Rule(Box<rules::RuleChange>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActivationCost {
    Tap,
}
