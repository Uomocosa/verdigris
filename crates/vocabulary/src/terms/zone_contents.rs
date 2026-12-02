use crate::terms;
use bevy::prelude::{Component, Entity};
use derive_more::{Deref, DerefMut};

/// The objects currently in a zone.
#[derive(Component, Debug, Clone, PartialEq, Eq, Deref, DerefMut)]
#[relationship_target(relationship = terms::InZone)]
pub struct ZoneContents(Vec<Entity>);
