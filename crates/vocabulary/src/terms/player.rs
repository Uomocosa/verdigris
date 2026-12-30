use crate::logic;
use crate::terms;
use bevy::prelude::Component;

/// 102.1.
///
/// A player is one of the people in the game. The active player is the player whose turn it is. The
/// other players are nonactive players.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Player;

impl logic::ComponentIdentity for Player {
    const ID: terms::ComponentId = terms::ComponentId("player");
}
