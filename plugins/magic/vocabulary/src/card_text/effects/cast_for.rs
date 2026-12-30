use crate::logic;
use crate::terms;

#[must_use]
pub fn cast_for(alternative: terms::ActionCost) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::CastForAlternativeCost(Box::new(
        alternative,
    )))
}
