use crate::logic;
use crate::terms;

#[must_use]
pub fn phase_in_all(filter: impl Into<logic::Filter>) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::PhaseInAll(filter.into()))
}
