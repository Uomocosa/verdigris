use crate::card_text::abilities::typed_trigger::TypedTrigger;
use crate::logic;
use crate::terms;
use derive_more::Deref;

/// The next beginning of a named step, as a trigger condition (CR 603.7b). Without `.of(..)` it
/// is the next beginning of that step for any player; `.of(YOU)` names whose step it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deref)]
pub struct NextBeginning(pub logic::Step);

#[rustfmt::skip]
impl NextBeginning {
    #[must_use]
    pub fn of(self, players: impl Into<logic::Players>) -> TypedTrigger<logic::NoRoles> {
        TypedTrigger::new(terms::TriggerEvent::BeginningOfNext(*self, players.into()))
    }
}

#[rustfmt::skip]
impl From<NextBeginning> for TypedTrigger<logic::NoRoles> {
    fn from(next: NextBeginning) -> Self { next.of(logic::Players::All) }
}
