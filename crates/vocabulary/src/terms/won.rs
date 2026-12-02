use bevy::prelude::Component;

/// 104.2a
///
/// A player still in the game wins the game if that player’s opponents have all left the game. This
/// happens immediately and overrides all effects that would preclude that player from winning the
/// game.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Won;
