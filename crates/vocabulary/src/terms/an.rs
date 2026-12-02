use crate::logic;
use derive_more::Deref;

/// One player chosen from the named group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct An(pub logic::Players);
