use bevy::prelude::Component;

/// A creature that has a creature blocking it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Blocked;
