use bevy::prelude::Resource;
use derive_more::{Deref, DerefMut};

use crate::legality;

#[derive(Resource, Debug, Default, Deref, DerefMut)]
pub struct LegalityFailure(pub Vec<legality::TranslationError>);
