use crate::logic;
use crate::terms;

#[must_use]
pub fn pay(cost: impl Into<terms::ScaledCost>) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::Pay(cost.into()))
}
