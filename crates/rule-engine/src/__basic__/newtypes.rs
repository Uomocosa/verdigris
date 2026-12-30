use bevy::prelude::SystemSet;
use derive_more::Deref;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash, Deref)]
pub struct Rule(pub &'static str);
