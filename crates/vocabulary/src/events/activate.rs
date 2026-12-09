use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Restriction: the creature has not been under its controller's control since their most
/// recent turn began (CR 602.5a).
pub const SUMMONING_SICK: logic::RestrictionId =
    logic::RestrictionId::rule("602.5a/controlled-since-turn-began");

/// The CR 602.2 activate-ability game action: a player activates an activated ability of a
/// permanent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Activate {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub player: terms::PlayerId,
    /// How many tap ({T}) or untap ({Q}) symbols the activation cost includes
    /// (CR 107.5, 107.6); 0 or 1 in practice.
    #[arg]
    pub permanent_symbols: u32,
    /// The activated ability's position in the permanent's ordered list of activated abilities
    /// (602.5b: a use restriction follows that ability and object, even after a control change).
    #[arg]
    pub ability: u32,
}

impl Event for Activate {
    const ID: terms::EventId = terms::EventId("602.2/activate-ability");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}
