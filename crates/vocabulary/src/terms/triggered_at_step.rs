use crate::terms;
use bevy::prelude::Component;
use derive_more::Deref;

/// The triggered abilities of a permanent that fire at a named step, one entry per ability.
/// 702.24b: each instance of cumulative upkeep triggers separately, so a permanent can hold
/// several.
#[derive(Component, Debug, Clone, PartialEq, Eq, Deref)]
pub struct TriggeredAtStep(pub Vec<terms::TriggeredAbility>);
