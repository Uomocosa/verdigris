use crate::events;
use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// One player or group of players a condition is asked about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Subject {
    One(terms::ArgRef),
    Each(logic::Players),
    An(logic::Players),
}

#[rustfmt::skip]
impl From<terms::ArgRef> for Subject {
    fn from(reference: terms::ArgRef) -> Self { Self::One(reference) }
}

#[rustfmt::skip]
impl From<logic::Created> for Subject {
    fn from(created: logic::Created) -> Self { Self::One(terms::ArgRef::from(created)) }
}

#[rustfmt::skip]
impl From<events::MoveToZoneRoles> for Subject {
    fn from(roles: events::MoveToZoneRoles) -> Self { Self::One(terms::ArgRef::from(roles)) }
}

#[rustfmt::skip]
impl From<terms::ArgId> for Subject {
    fn from(id: terms::ArgId) -> Self { Self::One(terms::ArgRef::Arg(id)) }
}

#[rustfmt::skip]
impl From<logic::Players> for Subject {
    fn from(players: logic::Players) -> Self { Self::Each(players) }
}

#[rustfmt::skip]
impl From<terms::An> for Subject {
    fn from(an: terms::An) -> Self { Self::An(*an) }
}

#[rustfmt::skip]
impl From<terms::PlayerId> for Subject {
    fn from(player: terms::PlayerId) -> Self { Self::One(terms::ArgRef::Entity(*player)) }
}

#[rustfmt::skip]
impl From<logic::You> for Subject {
    fn from(you: logic::You) -> Self { Self::One(terms::ArgRef::from(you)) }
}

#[rustfmt::skip]
#[atomic_delegates]
impl From<terms::This> for Subject {
    fn from(this: terms::This) -> Self {}
}
