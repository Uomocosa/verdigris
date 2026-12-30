use bevy::prelude::{Or, With};

use crate::terms::{GameIsADraw, Lost};

/// The query filter for a player who lost or drew the game.
pub type LostOrGameIsADraw = Or<(With<Lost>, With<GameIsADraw>)>;
