use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Restriction: the player does not have priority (CR 116.2h).
pub const NO_PRIORITY: logic::RestrictionId = logic::RestrictionId::rule("116.2h/no-priority");
/// Restriction: it is not the player's turn (CR 116.2h).
pub const NOT_OWN_TURN: logic::RestrictionId = logic::RestrictionId::rule("116.2h/not-own-turn");
/// Restriction: the card is not in the player's hand (CR 702.143a).
pub const NOT_IN_HAND: logic::RestrictionId = logic::RestrictionId::rule("702.143a/not-in-hand");
/// Restriction: the player does not own the card (CR 702.143a).
pub const NOT_OWNED: logic::RestrictionId = logic::RestrictionId::rule("702.143a/not-owned");
/// Restriction: the card has no foretell ability (CR 702.143a).
pub const NO_FORETELL_ABILITY: logic::RestrictionId =
    logic::RestrictionId::rule("702.143a/no-foretell-ability");
/// Restriction: the {2} cannot be paid (CR 702.143a).
pub const CANNOT_PAY: logic::RestrictionId = logic::RestrictionId::rule("702.143a/cannot-pay");

/// The CR 702.143a foretell game action: a player pays {2} and exiles a card with foretell
/// from their hand face down. The special action itself is 116.2h.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Foretell {
    #[arg]
    pub card: Entity,
    #[arg(would_be_controller)]
    pub player: terms::PlayerId,
}

impl Event for Foretell {
    const ID: terms::EventId = terms::EventId("702.143a/foretell");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use super::CANNOT_PAY;
    use super::Foretell;
    use super::NO_FORETELL_ABILITY;
    use super::NO_PRIORITY;
    use super::NOT_IN_HAND;
    use super::NOT_OWN_TURN;
    use super::NOT_OWNED;

    #[test]
    fn foretell_args_are_bound() {
        assert_eq!(Foretell::ID, terms::EventId("702.143a/foretell"));
        assert_eq!(Foretell::HOLDER, terms::ArgRef::Arg(Foretell::PLAYER));
        assert_eq!(Foretell::args(), &[Foretell::CARD, Foretell::PLAYER,]);
    }
    #[test]
    fn foretell_restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../../docs/MagicCompRules-20250919.txt");
        for id in [
            NO_PRIORITY,
            NOT_OWN_TURN,
            NOT_IN_HAND,
            NOT_OWNED,
            NO_FORETELL_ABILITY,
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
