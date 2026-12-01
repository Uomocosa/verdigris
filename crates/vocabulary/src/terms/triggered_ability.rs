use crate::effects;
use crate::rules;
use crate::terms::TriggerEvent;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriggeredAbility {
    pub event: TriggerEvent,
    pub intervening_if: Option<rules::Condition>,
    pub effect: effects::Effect,
}
