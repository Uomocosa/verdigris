use crate::terms::{Change, Target};

/// The rule change a replacement or continuous effect applies.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RuleChange {
    pub target: Target,
    pub change: Change,
}
