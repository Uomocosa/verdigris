use crate::logic;
use crate::terms;
use bevy::prelude::Component;

/// A creature that has a creature blocking it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Blocked;

impl logic::ComponentIdentity for Blocked {
    const ID: terms::ComponentId = terms::ComponentId("blocked");
}
