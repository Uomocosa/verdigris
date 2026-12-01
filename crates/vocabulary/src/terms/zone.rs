use crate::logic;
use crate::terms;
use bevy::prelude::Component;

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
