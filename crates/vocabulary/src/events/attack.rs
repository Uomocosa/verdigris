use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Restriction: the attacker is not a creature (CR 508.1a).
pub const NOT_A_CREATURE: logic::RestrictionId =
    logic::RestrictionId::rule("508.1a/not-a-creature");
/// Restriction: the active player does not control the attacker (CR 508.1a).
pub const NOT_CONTROLLED: logic::RestrictionId =
    logic::RestrictionId::rule("508.1a/not-controlled");
/// Restriction: the attacker is tapped (CR 508.1a).
pub const TAPPED: logic::RestrictionId = logic::RestrictionId::rule("508.1a/tapped");
/// Restriction: the attacker has not been controlled since this turn began (CR 508.1a).
pub const SUMMONING_SICK: logic::RestrictionId =
    logic::RestrictionId::rule("508.1a/controlled-since-turn-began");

/// The CR 508.1a attack game action: a creature attacks a player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Attack {
    #[arg]
    pub attacker: Entity,
    #[arg]
    pub player: terms::PlayerId,
}

impl Event for Attack {
    const ID: terms::EventId = terms::EventId("508.1a/attack");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::ATTACKER);
}
