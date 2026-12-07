use derive_more::Deref;
use thiserror::Error;

use crate::terms;

/// A mana symbol whose cost `Cost` cannot represent (107.4, 202).
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq, Deref)]
#[error("unsupported mana symbol: {0:?}")]
pub struct UnsupportedManaSymbol(pub terms::ManaSymbol);

// no test_usage necessary
