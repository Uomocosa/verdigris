use crate::logic;
use crate::terms;

#[must_use]
pub const fn beginning_of(step: logic::Step) -> terms::BeginningOf {
    terms::BeginningOf(step)
}
