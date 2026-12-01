use crate::terms::{Change, Target};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RuleChange {
    pub target: Target,
    pub change: Change,
}
