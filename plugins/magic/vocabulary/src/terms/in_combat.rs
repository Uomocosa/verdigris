use crate::logic;
use bevy::prelude::{Or, With};

use crate::terms::{Attacking, Blocked};

/// The query filter for attacking, blocking and blocked creatures.
pub type InCombat = Or<(With<Attacking>, With<logic::Blocking>, With<Blocked>)>;
