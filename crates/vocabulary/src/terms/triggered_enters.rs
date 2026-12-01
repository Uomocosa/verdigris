use bevy::prelude::Component;
use derive_more::Deref;

use crate::terms::TriggeredAbility;

#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct TriggeredEnters(pub TriggeredAbility);
