use derive_more::Deref;

/// The name of a definition a card can refer to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct DefinitionId(pub &'static str);
