use crate::rules;
use crate::terms;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trigger {
    pub event: terms::TriggerEvent,
    pub intervening_if: Option<rules::Condition>,
}

impl From<terms::TriggerEvent> for Trigger {
    fn from(event: terms::TriggerEvent) -> Self {
        Self {
            event,
            intervening_if: None,
        }
    }
}
