use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use atomic_delegate_macros::atomic_delegate;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Restriction: the damage amount is zero (CR 120.8).
pub const ZERO_DAMAGE: logic::RestrictionId = logic::RestrictionId::rule("120.8/zero-damage");

/// The CR 120.3 game action of a source dealing damage to a recipient.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct DealDamage {
    #[arg]
    pub source: Entity,
    #[arg]
    pub recipient: Entity,
    #[arg]
    pub amount: u32,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for DealDamage {
    const ID: terms::EventId = terms::EventId("120.3/deal-damage");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::SOURCE);

    #[rustfmt::skip]
    fn affected(&self) -> Vec<Entity> { vec![self.recipient] }

    #[atomic_delegate(DealDamage, Event)]
    fn prevented(&self, prevented: u32) -> Option<Self> {}
}
