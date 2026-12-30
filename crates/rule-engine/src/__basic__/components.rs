use std::sync::Mutex;

use bevy::prelude::Component;
use derive_more::Deref;

use crate::StoredAnswer;

#[derive(Component, Default, Deref)]
pub struct AnswerStore(pub Mutex<Vec<StoredAnswer>>);
