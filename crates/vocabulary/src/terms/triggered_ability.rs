use crate::logic;
use crate::terms;

/// 603.1.
///
/// Triggered abilities have a trigger condition and an effect. They are written as
/// “[When/Whenever/At] [trigger condition or event], [effect]. [Instructions (if any).]”
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TriggeredAbility {
    pub event: terms::TriggerEvent,
    pub provided: Option<logic::Condition>,
    pub intervening_if: Option<logic::Condition>,
    pub effect: logic::Effect,
}
