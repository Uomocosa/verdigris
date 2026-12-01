use crate::logic;
use crate::logic::hook_event::HookEvent;
use crate::terms;
use atomic_delegate_macros::atomic_delegate;
use verdigris_event_derive::EventArgs;

pub const FROM_OPENING_HAND: logic::RestrictionId =
    logic::RestrictionId::rule("103.6/from-opening-hand");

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

    #[atomic_delegate(OpeningHandAction, HookEvent)]
    fn restrictions() -> Vec<terms::Restriction> {}
}

#[cfg(test)]
mod tests {
    use super::OpeningHandAction;
    use crate::HAND;
    use crate::card_text;
    use crate::events::opening_hand_action::FROM_OPENING_HAND;
    use crate::logic;
    use crate::logic::event_args::EventArgs;
    use crate::logic::hook_event::HookEvent;
    use crate::terms;
    use bevy::prelude::Entity;

    #[test]
    fn test_usage() {
        let card = terms::CardId(Entity::PLACEHOLDER);
        let event = OpeningHandAction { card };
        assert_eq!(event.card(), card);
        assert_eq!(
            OpeningHandAction::ID,
            terms::EventId("103.6/opening-hand-action")
        );
        let restrictions = OpeningHandAction::restrictions();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(restrictions[0].id, FROM_OPENING_HAND);
        assert_eq!(
            restrictions[0].condition,
            card_text::in_zone(HAND, logic::Hooked::<super::OpeningHandAction>::PLAYER,)
                .of(logic::Hooked::<super::OpeningHandAction>::CARD)
        );
        assert_eq!(OpeningHandAction::args(), &[OpeningHandAction::CARD]);
    }

    #[test]
    fn restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../../docs/MagicCompRules-20250919.txt");
        for restriction in OpeningHandAction::restrictions() {
            let id = restriction.id.to_string();
            if id.starts_with("test/") || id.starts_with("statics/") || id.starts_with("glossary/")
            {
                continue;
            }
            let (rule_number, _) = id.split_once('/').expect("restriction id cites its rule");
            assert!(
                RULES_TEXT.lines().any(|line| line.starts_with(&format!("{rule_number} "))
                    || line.starts_with(&format!("{rule_number}."))),
                "restriction {:?} rule number not found in Comprehensive Rules",
                restriction.id,
            );
        }
    }
}
