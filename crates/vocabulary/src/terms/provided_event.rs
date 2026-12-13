use crate::logic;
use crate::terms;

/// A past event that met a definition, as a pattern for `happened`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProvidedEvent {
    pub definition: logic::Condition,
    pub subject: logic::Filter,
    pub at: Option<terms::ArgRef>,
}
