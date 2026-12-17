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

    use super::NO_LAND_PLAYS_LEFT;
    use super::NO_PRIORITY;
    use super::NOT_A_LAND_CARD;
    use super::NOT_IN_HAND;
    use super::NOT_MAIN_PHASE;
    use super::NOT_OWN_TURN;
    use super::NOT_OWNED;
    use super::Play;
    use super::STACK_NOT_EMPTY;

    #[test]
    fn play_args_are_bound() {
        assert_eq!(Play::ID, terms::EventId("305.1/play"));
        assert_eq!(Play::HOLDER, terms::ArgRef::Arg(Play::PLAYER));
        assert_eq!(Play::args(), &[Play::CARD, Play::PLAYER,]);
    }
    #[test]
    fn play_restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../../docs/MagicCompRules-20250919.txt");
        for id in [
            NO_PRIORITY,
            NOT_IN_HAND,
            NOT_A_LAND_CARD,
            NOT_MAIN_PHASE,
            STACK_NOT_EMPTY,
            NOT_OWNED,
            NOT_OWN_TURN,
            NO_LAND_PLAYS_LEFT,
        ] {
            let id = id.to_string();
            if id.starts_with("test/") || id.starts_with("statics/") || id.starts_with("glossary/")
            {
                continue;
            }
            let (rule_number, _) = id.split_once('/').expect("restriction id cites its rule");
            assert!(
                RULES_TEXT.lines().any(|line| line.starts_with(&format!("{rule_number} "))
                    || line.starts_with(&format!("{rule_number}."))),
                "restriction {id:?} rule number not found in Comprehensive Rules",
            );
        }
    }
}
