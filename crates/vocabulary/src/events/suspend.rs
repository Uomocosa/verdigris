use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Restriction: the player does not have priority (CR 116.2f).
pub const NO_PRIORITY: logic::RestrictionId = logic::RestrictionId::rule("116.2f/no-priority");
/// Restriction: the card could not begin to be cast from hand (CR 702.62a/c).
pub const CANNOT_BEGIN_CASTING: logic::RestrictionId =
    logic::RestrictionId::rule("702.62a/cannot-begin-casting");
/// Restriction: the card is not in the player's hand (CR 702.62a).
pub const NOT_IN_HAND: logic::RestrictionId = logic::RestrictionId::rule("702.62a/not-in-hand");
/// Restriction: the player does not own the card (CR 702.62a).
pub const NOT_OWNED: logic::RestrictionId = logic::RestrictionId::rule("702.62a/not-owned");
/// Restriction: the card has no suspend ability (CR 702.62a).
pub const NO_SUSPEND_ABILITY: logic::RestrictionId =
    logic::RestrictionId::rule("702.62a/no-suspend-ability");
/// Restriction: the suspend cost cannot be paid (CR 702.62a).
pub const CANNOT_PAY: logic::RestrictionId = logic::RestrictionId::rule("702.62a/cannot-pay");

/// The CR 702.62a suspend game action: a player pays the suspend cost and exiles a card
/// with suspend from their hand with N time counters on it. The special action itself is
/// 116.2f.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Suspend {
    #[arg]
    pub card: Entity,
    #[arg(would_be_controller)]
    pub player: terms::PlayerId,
}

impl Event for Suspend {
    const ID: terms::EventId = terms::EventId("702.62a/suspend");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use super::CANNOT_BEGIN_CASTING;
    use super::CANNOT_PAY;
    use super::NO_PRIORITY;
    use super::NO_SUSPEND_ABILITY;
    use super::NOT_IN_HAND;
    use super::NOT_OWNED;
    use super::Suspend;

    #[test]
    fn suspend_args_are_bound() {
        assert_eq!(Suspend::ID, terms::EventId("702.62a/suspend"));
        assert_eq!(Suspend::HOLDER, terms::ArgRef::Arg(Suspend::PLAYER));
        assert_eq!(Suspend::args(), &[Suspend::CARD, Suspend::PLAYER,]);
    }
    #[test]
    fn suspend_restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../../docs/MagicCompRules-20250919.txt");
        for id in [
            NO_PRIORITY,
            CANNOT_BEGIN_CASTING,
            NOT_IN_HAND,
            NOT_OWNED,
            NO_SUSPEND_ABILITY,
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
