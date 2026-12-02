use crate::logic;
use crate::terms;
use bevy::prelude::Component;

/// 400.1.
///
/// A zone is a place where objects can be during a game. There are normally seven zones: library,
/// hand, battlefield, graveyard, stack, exile, and command. Some older cards also use the ante
/// zone. Each player has their own library, hand, and graveyard. The other zones are shared by all
/// players.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Zone {
    Library,
    Hand,
    Battlefield,
    Graveyard,
    Exile,
    Stack,
}

impl From<terms::SharedZone> for Zone {
    fn from(_: terms::SharedZone) -> Self {
        Self::Stack
    }
}

#[rustfmt::skip]
impl PartialEq<terms::SharedZone> for Zone {
    fn eq(&self, other: &terms::SharedZone) -> bool { *self == Self::from(*other) }
}

#[rustfmt::skip]
impl Zone {
    #[must_use]
    pub fn of(self, player: impl Into<logic::Players>) -> terms::ZoneRef { terms::ZoneRef::from(self).of(player.into()) }
}
