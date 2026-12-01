use crate::logic;
use crate::terms;
use derive_more::Deref;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct BeginningOf(pub logic::Step);

#[rustfmt::skip]
impl BeginningOf {
    #[must_use]
    pub fn of(self, players: impl Into<logic::Players>) -> terms::TriggerEvent {
        terms::TriggerEvent::BeginningOfStep(*self, players.into())
    }
}
