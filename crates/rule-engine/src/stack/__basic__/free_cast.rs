use bevy::prelude::Entity;

use crate::cards;
use crate::stack;
use magic_vocabulary::terms;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FreeCast {
    pub card: Entity,
    pub definition: cards::CardDefinition,
    pub owner: cards::Owner,
    pub has_token: bool,
    pub stack_zone: Entity,
    pub from_zone: Entity,
    pub from: terms::ZoneName,
    pub alternative: terms::ActionCost,
    pub outcome: Option<stack::CastDuringResolutionOutcome>,
}
