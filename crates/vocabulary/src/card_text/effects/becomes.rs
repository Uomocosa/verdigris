use crate::logic;
use crate::terms;

#[must_use]
pub const fn becomes(designation: terms::Designation) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::BecomeDesignation(designation))
}
