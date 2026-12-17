use bevy::prelude::Resource;
use derive_more::{Deref, DerefMut};

use crate::datalog;

#[derive(Resource, Debug, Default, Deref, DerefMut)]
pub struct TranslationFailures(pub Vec<datalog::TranslationError>);
