use bevy::prelude::Component;
use derive_more::Deref;

use crate::terms::PowerToughness;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct EffectivePT(pub PowerToughness);
