use crate::logic;
use crate::terms;

#[must_use]
pub fn devoured(count: impl Into<terms::Amount>) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::Devour(count.into()))
}
