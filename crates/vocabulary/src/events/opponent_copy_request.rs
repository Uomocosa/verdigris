use crate::terms;

use bevy::prelude::{Entity, Message};

/// A request for the caster to choose an opponent who copies the spell (702.144a:
/// “If you copy the spell, choose an opponent. That player copies the spell”).
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct OpponentCopyRequest {
    pub spell: Entity,
    pub chooser: terms::PlayerId,
    pub cause: terms::EventId,
}
