use crate::logic;
use crate::terms;

#[must_use]
pub fn delayed(ability: terms::TriggeredAbility) -> logic::Delayed {
    logic::Delayed(logic::Effect::from_kind(
        terms::EffectKind::CreateDelayedTrigger(Box::new(ability)),
    ))
}
