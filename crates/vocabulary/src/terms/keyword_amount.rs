use derive_more::Deref;

/// The N of a keyword ability such as bushido N.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct KeywordAmount(pub i32);
