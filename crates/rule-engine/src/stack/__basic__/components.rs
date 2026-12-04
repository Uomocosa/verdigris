use bevy::prelude::{Component, Entity};
use derive_more::Deref;

use crate::abilities;
use crate::cards;
use crate::effects;
use crate::rules;
use crate::stack;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct ChosenTarget(pub Entity);

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct PendingTrigger {
    pub source: Entity,
    pub object: Option<Entity>,
    pub ability: abilities::TriggeredAbility,
    pub event_args: stack::TriggerEventArgs,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastingStage {
    AwaitingTargets,
    AwaitingPayment,
}

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct AbilityOnStack {
    pub source: Entity,
    pub object: Option<Entity>,
    pub intervening_if: Option<rules::Condition>,
    pub effect: effects::Effect,
    pub event_args: stack::TriggerEventArgs,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnpaidCost {
    pub mana: cards::Cost,
    pub permanent: Option<abilities::PermanentActivation>,
}
