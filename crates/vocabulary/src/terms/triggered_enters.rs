use crate::terms;
use bevy::prelude::Component;
use derive_more::Deref;

/// A triggered ability that fires when an object enters a zone.
#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct TriggeredEnters(pub terms::TriggeredAbility);
