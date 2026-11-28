use bevy::prelude::Resource;
use derive_more::Deref;

#[derive(Resource, Debug, Default, Deref)]
pub struct DatalogDisagreement(pub Option<String>);
