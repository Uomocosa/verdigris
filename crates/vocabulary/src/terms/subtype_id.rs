use derive_more::Deref;

/// 205.3a
///
/// A card can have one or more subtypes printed on its type line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct SubtypeId(pub &'static str);
