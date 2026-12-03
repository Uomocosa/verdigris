use bevy::prelude::Component;
use derive_more::Deref;

use crate::cards;

#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct LastKnown(pub cards::Characteristics);
