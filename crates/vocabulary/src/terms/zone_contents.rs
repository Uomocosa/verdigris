use bevy::prelude::{Component, Entity};
use derive_more::{Deref, DerefMut};

use crate::terms::InZone;

#[derive(Component, Debug, Clone, PartialEq, Eq, Deref, DerefMut)]
#[relationship_target(relationship = InZone)]
pub struct ZoneContents(Vec<Entity>);
