use crate::terms;
use bevy::prelude::Component;
use derive_more::Deref;

#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct TriggeredAtStep(pub terms::TriggeredAbility);
