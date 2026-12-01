use bevy::prelude::{With, Without};

use crate::terms::{LeftTheGame, Player};

pub type StillInTheGame = (With<Player>, Without<LeftTheGame>);
