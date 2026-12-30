use crate::HARNESSED;
use crate::logic;
use crate::terms;

#[must_use]
pub fn harness(object: impl Into<terms::ArgRef>) -> logic::Effect {
    let arg: terms::ArgRef = object.into();
    logic::Effect::from_kind(terms::EffectKind::BecomeDesignation(HARNESSED))
        .object_from(arg)
        .if_(!logic::Condition::HasDesignation(HARNESSED).of(arg))
}
