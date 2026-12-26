use crate::logic;
use crate::terms;

#[must_use]
pub fn cast_without_paying_objects(reference: impl Into<terms::ArgRef>) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::CastObjects(reference.into()))
}
