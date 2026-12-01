use bevy::prelude::{Or, With};

use crate::terms::{GameIsADraw, Lost};

pub type LostOrGameIsADraw = Or<(With<Lost>, With<GameIsADraw>)>;
