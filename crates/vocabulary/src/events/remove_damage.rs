use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// 120.6.
///
/// Damage marked on a creature remains until the cleanup step, even if that permanent stops being
/// a creature. If the total damage marked on a creature is greater than or equal to its toughness,
/// that creature has been dealt lethal damage and is destroyed as a state-based action (see rule
/// 704). All damage marked on a permanent is removed when it regenerates (see rule 701.19,
/// “Regenerate”) and during the cleanup step (see rule 514.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct RemoveDamage {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for RemoveDamage {
    const ID: terms::EventId = terms::EventId("120.6/remove-damage");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}
