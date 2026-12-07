use std::collections::HashMap;

use bevy::prelude::{Entity, Resource};
use derive_more::{Deref, DerefMut};

use crate::zones;

#[derive(Resource, Debug, Default, Deref, DerefMut)]
pub struct LastKnownBeforeStateBasedActions(pub HashMap<Entity, zones::LastKnown>);
