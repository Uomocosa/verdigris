use crate::logic;
use crate::terms;

#[must_use]
pub fn sacrifice(what: impl Into<terms::Sacrificed>) -> logic::Effect {
    logic::Effect::from(what.into())
}
