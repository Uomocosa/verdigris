use crate::terms;
use atomic_delegate_macros::atomic_delegates;

use crate::terms::{Change, Target};

/// The rule change a replacement or continuous effect applies.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct RuleChange {
    pub target: Target,
    pub change: Change,
}

#[atomic_delegates]
impl RuleChange {
    pub(crate) fn stamp_paid_instance(&mut self, id: terms::KeywordId, instance: u32) {}
}
