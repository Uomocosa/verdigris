use crate::terms;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Replacement {
    EntersTapped,
    EntersWithCounters(terms::CounterAmount),
    Rule(Box<terms::RuleChange>),
}
