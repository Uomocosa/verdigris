use crate::terms;
use bevy::prelude::Component;
use derive_more::Deref;

/// A triggered ability that fires at a named step.
#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct TriggeredAtStep(pub terms::TriggeredAbility);
