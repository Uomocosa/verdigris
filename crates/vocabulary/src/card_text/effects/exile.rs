use crate::logic;
use crate::terms;

#[must_use]
pub fn exile(subject: impl Into<terms::Exiled>) -> logic::Effect {
    logic::Effect::from(subject.into())
}
