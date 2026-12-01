use crate::terms::{DefinitionId, Statement};

/// A named definition of a term a card can refer to.
pub type Definition = Statement<DefinitionId>;
