use derive_more::Deref;

use crate::logic::Players;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct An(pub Players);
