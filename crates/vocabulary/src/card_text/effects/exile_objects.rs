use crate::logic;
use crate::terms;

#[must_use]
pub fn exile_objects(reference: impl Into<terms::ArgRef>) -> logic::Effect {
    logic::Effect::from_kind(terms::EffectKind::ExileObjects(reference.into()))
}
