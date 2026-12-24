use crate::logic;
use crate::terms;

#[must_use]
pub const fn beginning_of(step: logic::Step) -> terms::BeginningOf {
    terms::BeginningOf(step)
}

#[must_use]
pub const fn the_next(step: logic::Step) -> terms::NextBeginning {
    terms::NextBeginning(step)
}
