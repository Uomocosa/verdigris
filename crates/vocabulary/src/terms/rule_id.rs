use derive_more::Deref;

/// The name of the Comprehensive Rules paragraph a limit comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct RuleId(pub &'static str);
