use crate::logic;
use bevy::prelude::{Or, With};

use crate::terms::{Attacking, Blocked};

pub type InCombat = Or<(With<Attacking>, With<logic::Blocking>, With<Blocked>)>;
