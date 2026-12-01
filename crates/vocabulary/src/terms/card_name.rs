use derive_more::{Deref, From};

/// The name printed on a card.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deref, From)]
#[from(forward)]
pub struct CardName(pub String);
