use bevy::prelude::{Component, Entity};
use derive_more::Deref;

use crate::terms::ZoneContents;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
#[relationship(relationship_target = ZoneContents)]
pub struct InZone(pub Entity);
