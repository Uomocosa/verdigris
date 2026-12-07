use crate::card_text::abilities::typed_trigger::TypedTrigger;
use crate::logic;
use crate::terms;
use derive_more::Deref;

/// The start of a named step, as a trigger condition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct BeginningOf(pub logic::Step);

#[rustfmt::skip]
impl BeginningOf {
    #[must_use]
    pub fn of(self, players: impl Into<logic::Players>) -> TypedTrigger<logic::NoRoles> {
        TypedTrigger::new(terms::TriggerEvent::BeginningOfStep(*self, players.into()).into())
    }
}
