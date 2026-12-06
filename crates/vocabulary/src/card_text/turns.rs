use crate::card_text::abilities::typed_trigger::TypedTrigger;
use crate::logic;
use crate::terms;

#[must_use]
pub const fn beginning_of(step: logic::Step) -> terms::BeginningOf {
    terms::BeginningOf(step)
}

#[must_use]
pub fn the_next(step: logic::Step) -> TypedTrigger<logic::NoRoles> {
    TypedTrigger::the_next(step)
}
