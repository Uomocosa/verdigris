use crate::logic;
use crate::terms;
use bevy::prelude::{Entity, Message};

/// Choice id for an untargeted choice made while an effect resolves (608.2d), when the
/// card names no purpose of its own.
pub const CHOOSE_OBJECTS: terms::ChoiceId = terms::ChoiceId("608.2d/choose");

/// A request for a player to choose objects while a spell or ability resolves (608.2d).
///
/// `then`, when present, is applied to each chosen object; a purpose without `then` is
/// answered by the rule that owns the purpose.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct ChooseRequest {
    pub player: terms::PlayerId,
    pub count: u32,
    pub cause: terms::EventId,
    /// The source of the spell or ability asking for the choice.
    pub source: Entity,
    /// The stack object whose resolution is asking (the source when there is none).
    pub spell: Entity,
    pub filter: logic::Filter,
    pub purpose: terms::ChoiceId,
    pub then: Option<Box<logic::Effect>>,
}
