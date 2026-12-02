use crate::logic;
use crate::terms;

/// A trigger condition with an optional intervening condition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trigger {
    pub event: terms::TriggerEvent,
    pub provided: Option<logic::Condition>,
    pub intervening_if: Option<logic::Condition>,
}

impl From<terms::TriggerEvent> for Trigger {
    fn from(event: terms::TriggerEvent) -> Self {
        Self {
            event,
            provided: None,
            intervening_if: None,
        }
    }
}
