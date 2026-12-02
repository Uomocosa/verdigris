use crate::terms;
use bevy::prelude::{Component, Entity};
use derive_more::Deref;

/// The zone entity an object currently occupies.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
#[relationship(relationship_target = terms::ZoneContents)]
pub struct InZone(pub Entity);
