use crate::logic;
use crate::terms;

#[must_use]
pub fn phase_out_all(filter: impl Into<logic::Filter>) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::PhaseOutAll(filter.into()))
}
