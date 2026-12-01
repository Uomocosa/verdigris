use derive_more::Deref;

/// The name of a result read from an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct ResultId(pub &'static str);
