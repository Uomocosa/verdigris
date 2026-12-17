use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Restriction: the player does not have priority (CR 305.1).
pub const NO_PRIORITY: logic::RestrictionId = logic::RestrictionId::rule("305.1/no-priority");
/// Restriction: the land card is not in the player's hand (CR 305.1).
pub const NOT_IN_HAND: logic::RestrictionId = logic::RestrictionId::rule("305.1/not-in-hand");
/// Restriction: the card is not a land card (CR 305.1).
pub const NOT_A_LAND_CARD: logic::RestrictionId =
    logic::RestrictionId::rule("305.1/not-a-land-card");
/// Restriction: it is not a main phase of the player's turn (CR 305.1).
pub const NOT_MAIN_PHASE: logic::RestrictionId = logic::RestrictionId::rule("305.1/not-main-phase");
/// Restriction: the stack is not empty (CR 305.1).
pub const STACK_NOT_EMPTY: logic::RestrictionId =
    logic::RestrictionId::rule("305.1/stack-not-empty");
/// Restriction: the player does not own the land card (CR 305.1).
pub const NOT_OWNED: logic::RestrictionId = logic::RestrictionId::rule("305.1/not-owned");
/// Restriction: it is not the player's turn (CR 305.3).
pub const NOT_OWN_TURN: logic::RestrictionId = logic::RestrictionId::rule("305.3/not-own-turn");
/// Restriction: the player has no land plays left this turn (CR 305.2).
pub const NO_LAND_PLAYS_LEFT: logic::RestrictionId =
    logic::RestrictionId::rule("305.2/no-land-plays-left");

/// The CR 305.1 play game action: a player plays a land.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Play {
    #[arg]
    pub card: Entity,
    #[arg(would_be_controller)]
    pub player: terms::PlayerId,
}

impl Event for Play {
    const ID: terms::EventId = terms::EventId("305.1/play");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use super::Play;

    #[test]
    fn play_args_are_bound() {
        assert_eq!(Play::ID, terms::EventId("305.1/play"));
        assert_eq!(Play::HOLDER, terms::ArgRef::Arg(Play::PLAYER));
        assert_eq!(Play::args(), &[Play::CARD, Play::PLAYER,]);
    }
}
