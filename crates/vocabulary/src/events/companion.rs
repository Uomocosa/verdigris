use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Restriction: the player does not have priority (CR 116.2g).
pub const NO_PRIORITY: logic::RestrictionId = logic::RestrictionId::rule("116.2g/no-priority");
/// Restriction: it is not a main phase of the player’s turn (CR 116.2g).
pub const NOT_MAIN_PHASE: logic::RestrictionId =
    logic::RestrictionId::rule("116.2g/not-main-phase");
/// Restriction: it is not the player’s turn (CR 116.2g).
pub const NOT_OWN_TURN: logic::RestrictionId = logic::RestrictionId::rule("116.2g/not-own-turn");
/// Restriction: the stack is not empty (CR 116.2g).
pub const STACK_NOT_EMPTY: logic::RestrictionId =
    logic::RestrictionId::rule("116.2g/stack-not-empty");
/// Restriction: the card was not revealed as the player’s companion before the game (CR 103.2b).
pub const NOT_REVEALED_COMPANION: logic::RestrictionId =
    logic::RestrictionId::rule("116.2g/not-revealed-companion");
/// Restriction: the player does not own the card (CR 116.2g).
pub const NOT_OWNED: logic::RestrictionId = logic::RestrictionId::rule("116.2g/not-owned");
/// Restriction: the card has no companion ability (CR 702.139a).
pub const NO_COMPANION_ABILITY: logic::RestrictionId =
    logic::RestrictionId::rule("702.139a/no-companion-ability");
/// Restriction: the {3} cannot be paid (CR 116.2g).
pub const CANNOT_PAY: logic::RestrictionId = logic::RestrictionId::rule("116.2g/cannot-pay");

/// The CR 116.2g companion game action: a player who has chosen a companion pays {3} and puts
/// that card from outside the game into their hand. The keyword ability is 702.139a.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Companion {
    #[arg]
    pub card: Entity,
    #[arg(would_be_controller)]
    pub player: terms::PlayerId,
}

impl Event for Companion {
    const ID: terms::EventId = terms::EventId("116.2g/companion");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use super::Companion;

    #[test]
    fn companion_args_are_bound() {
        assert_eq!(Companion::ID, terms::EventId("116.2g/companion"));
        assert_eq!(Companion::HOLDER, terms::ArgRef::Arg(Companion::PLAYER));
        assert_eq!(Companion::args(), &[Companion::CARD, Companion::PLAYER]);
    }
}
