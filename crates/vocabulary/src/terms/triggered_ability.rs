use crate::logic;
use crate::terms;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriggeredAbility {
    pub event: terms::TriggerEvent,
    pub intervening_if: Option<logic::Condition>,
    pub effect: logic::Effect,
}
