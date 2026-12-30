use magic_vocabulary::logic::hook_event::HookEvent;

use crate::events;
use crate::restrictions;
use crate::rules;

pub fn base_hook_restrictions<E: HookEvent>() -> Vec<rules::Restriction> {
    if E::ID == events::OpeningHandAction::ID {
        return restrictions::r103_6_opening_hand_action::r103_6_opening_hand_action();
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::logic::event::Event;
    use magic_vocabulary::logic::hook_event::HookEvent;

    use crate::HAND;
    use crate::events;
    use crate::rules;

    use super::base_hook_restrictions;

    #[test]
    fn test_usage() {
        let through_lookup = base_hook_restrictions::<events::OpeningHandAction>();
        let expected = [
            events::opening_hand_action::NOT_IN_OPENING_HAND.restriction(
                !!rules::in_zone(HAND.of(rules::Hooked::<events::OpeningHandAction>::PLAYER))
                    .of(rules::Hooked::<events::OpeningHandAction>::CARD),
            ),
        ];
        assert_eq!(through_lookup.len(), expected.len());
        for (left, right) in through_lookup.iter().zip(expected.iter()) {
            assert_eq!(left.id, right.id);
            assert_eq!(left.condition, right.condition);
            assert_eq!(left.unwaivable, right.unwaivable);
        }
        assert_eq!(
            crate::rules::Hooked::<events::OpeningHandAction>::ID,
            events::OpeningHandAction::ID,
            "Hooked shares its hook's ID, so base_restrictions serves the hooked shape"
        );
        assert_eq!(
            super::super::base_restrictions::base_restrictions::<
                crate::rules::Hooked<events::OpeningHandAction>,
            >(),
            through_lookup,
        );
    }
}
