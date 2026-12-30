use crate::terms;

/// A cost reduction read from the object paid with a named cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct PaidWithAmount {
    pub paid_with: terms::PaidWith,
    pub kind: terms::PaidWithKind,
}
