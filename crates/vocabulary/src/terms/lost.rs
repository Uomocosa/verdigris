use bevy::prelude::Component;

/// A player who has lost the game.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lost;
