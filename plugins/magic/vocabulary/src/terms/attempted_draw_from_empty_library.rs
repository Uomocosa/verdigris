use bevy::prelude::Component;

/// 121.4.
///
/// A player who attempts to draw a card from a library with no cards in it loses the game the next
/// time a player would receive priority. (This is a state-based action. See rule 704.)
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttemptedDrawFromEmptyLibrary;
