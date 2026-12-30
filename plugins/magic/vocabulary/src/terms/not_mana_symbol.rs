use thiserror::Error;

/// The question a non-mana symbol answers when a caller asks for a mana symbol.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("symbol is not a mana symbol")]
pub struct NotManaSymbol;
