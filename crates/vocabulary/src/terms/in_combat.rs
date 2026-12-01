use bevy::prelude::{Or, With};

use crate::logic::Blocking;
use crate::terms::{Attacking, Blocked};

pub type InCombat = Or<(With<Attacking>, With<Blocking>, With<Blocked>)>;
