use derive_more::Deref;

/// The name of a game event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct EventId(pub &'static str);
