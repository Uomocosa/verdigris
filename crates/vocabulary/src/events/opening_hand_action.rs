use crate::logic;
use crate::logic::hook_event::HookEvent;
use crate::terms;

use verdigris_event_derive::EventArgs;

/// Restriction: the card is not in its owner's opening hand (CR 103.6).
pub const NOT_IN_OPENING_HAND: logic::RestrictionId =
    logic::RestrictionId::rule("103.6/not-in-opening-hand");

/// A card taking an opening-hand action (CR 103.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct OpeningHandAction {
    #[arg]
    pub card: terms::CardId,
}

#[rustfmt::skip]
impl HookEvent for OpeningHandAction {
    const ID: terms::EventId = terms::EventId("103.6/opening-hand-action");

    fn card(&self) -> terms::CardId {
        self.card
    }
}

#[cfg(test)]
mod tests {
    use crate::logic::event_args::EventArgs;
    use crate::logic::hook_event::HookEvent;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::NOT_IN_OPENING_HAND;
    use super::OpeningHandAction;

    #[test]
    fn opening_hand_action_args_are_bound() {
        let card = terms::CardId(Entity::PLACEHOLDER);
        let event = OpeningHandAction { card };
        assert_eq!(event.card(), card);
        assert_eq!(
            OpeningHandAction::ID,
            terms::EventId("103.6/opening-hand-action")
        );
        assert_eq!(OpeningHandAction::args(), &[OpeningHandAction::CARD]);
    }
    #[test]
    fn opening_hand_action_restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../../docs/MagicCompRules-20250919.txt");
        for id in [NOT_IN_OPENING_HAND] {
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
