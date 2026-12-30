use bevy::prelude::{With, Without};

use crate::terms::{LeftTheGame, Player};

/// The query filter for players who have not left the game.
pub type StillInTheGame = (With<Player>, Without<LeftTheGame>);
