use derive_more::Deref;

/// The name of a choice a player is asked to make.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct ChoiceId(pub &'static str);
