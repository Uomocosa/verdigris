use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The spell or ability whose context is being announced (CR 603.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct AbilityContext {
    #[arg]
    pub spell_or_ability: Entity,
}

#[rustfmt::skip]
impl Event for AbilityContext {
    const ID: terms::EventId = terms::EventId("603.4/ability-context");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::SPELL_OR_ABILITY);
}
