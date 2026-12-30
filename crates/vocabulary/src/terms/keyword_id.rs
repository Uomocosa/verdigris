use derive_more::Deref;

/// The name of a keyword ability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct KeywordId(pub &'static str);
