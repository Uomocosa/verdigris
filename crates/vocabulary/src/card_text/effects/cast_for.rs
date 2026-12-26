use crate::logic;
use crate::terms;

#[must_use]
pub const fn cast_for(alternative: terms::AlternativeCost) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::CastForAlternativeCost(alternative))
}
