use vocabulary::logic::hook_event::HookEvent;

use crate::events;
use crate::legality_rules;
use crate::rules;

pub fn hook_restrictions_for<E: HookEvent>() -> Vec<rules::Restriction> {
    if E::ID == events::OpeningHandAction::ID {
        return legality_rules::r103_6_opening_hand_action::r103_6_opening_hand_action();
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use vocabulary::logic::event::Event;
    use vocabulary::logic::hook_event::HookEvent;

    use crate::HAND;
    use crate::events;
    use crate::rules;

    use super::hook_restrictions_for;

    #[test]
    fn test_usage() {
        let through_lookup = hook_restrictions_for::<events::OpeningHandAction>();
        let expected = [
            events::opening_hand_action::NOT_IN_OPENING_HAND.restriction(
                !!rules::in_zone(
                    HAND.into(),
                    rules::Hooked::<events::OpeningHandAction>::PLAYER,
                )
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
            "Hooked shares its hook's ID, so restrictions_for serves the hooked shape"
        );
        assert_eq!(
            super::super::restrictions_for::restrictions_for::<
                crate::rules::Hooked<events::OpeningHandAction>,
            >(),
            through_lookup,
        );
    }
}
