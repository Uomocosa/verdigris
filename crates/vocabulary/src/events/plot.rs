use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Restriction: the player does not have priority (CR 116.2k).
pub const NO_PRIORITY: logic::RestrictionId = logic::RestrictionId::rule("116.2k/no-priority");
/// Restriction: it is not the player's turn (CR 116.2k).
pub const NOT_OWN_TURN: logic::RestrictionId = logic::RestrictionId::rule("116.2k/not-own-turn");
/// Restriction: the stack is not empty (CR 702.170a).
pub const STACK_NOT_EMPTY: logic::RestrictionId =
    logic::RestrictionId::rule("702.170a/stack-not-empty");
/// Restriction: it is not a main phase (CR 702.170a).
pub const NOT_MAIN_PHASE: logic::RestrictionId =
    logic::RestrictionId::rule("702.170a/not-main-phase");
/// Restriction: the card is not in the player's hand (CR 702.170a).
pub const NOT_IN_HAND: logic::RestrictionId = logic::RestrictionId::rule("702.170a/not-in-hand");
/// Restriction: the player does not own the card (CR 702.170a).
pub const NOT_OWNED: logic::RestrictionId = logic::RestrictionId::rule("702.170a/not-owned");
/// Restriction: the card has no plot ability (CR 702.170a).
pub const NO_PLOT_ABILITY: logic::RestrictionId =
    logic::RestrictionId::rule("702.170a/no-plot-ability");
/// Restriction: the plot cost cannot be paid (CR 702.170a).
pub const CANNOT_PAY: logic::RestrictionId = logic::RestrictionId::rule("702.170a/cannot-pay");

/// The CR 702.170a plot game action: a player exiles a card with plot from their hand, pays
/// its plot cost, and it becomes a plotted card. The special action itself is 116.2k.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Plot {
    #[arg]
    pub card: Entity,
    #[arg(would_be_controller)]
    pub player: terms::PlayerId,
}

impl Event for Plot {
    const ID: terms::EventId = terms::EventId("702.170a/plot");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use super::CANNOT_PAY;
    use super::NO_PLOT_ABILITY;
    use super::NO_PRIORITY;
    use super::NOT_IN_HAND;
    use super::NOT_MAIN_PHASE;
    use super::NOT_OWN_TURN;
    use super::NOT_OWNED;
    use super::Plot;
    use super::STACK_NOT_EMPTY;

    #[test]
    fn plot_args_are_bound() {
        assert_eq!(Plot::ID, terms::EventId("702.170a/plot"));
        assert_eq!(Plot::HOLDER, terms::ArgRef::Arg(Plot::PLAYER));
        assert_eq!(Plot::args(), &[Plot::CARD, Plot::PLAYER,]);
    }
    #[test]
    fn plot_restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../../docs/MagicCompRules-20250919.txt");
        for id in [
            NO_PRIORITY,
            NOT_OWN_TURN,
            STACK_NOT_EMPTY,
            NOT_MAIN_PHASE,
            NOT_IN_HAND,
            NOT_OWNED,
            NO_PLOT_ABILITY,
            CANNOT_PAY,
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
