use vocabulary::rules::traits::hook_event::HookEvent;

use crate::events;
use crate::legality_rules;
use crate::rules;

pub fn hook_restrictions_for<E: HookEvent>() -> Vec<rules::Restriction> {
    if E::ID == events::OpeningHandAction::ID {
        return legality_rules::r103_6_opening_hand_action::r103_6_opening_hand_action();
    }
    E::restrictions()
}

#[cfg(test)]
mod tests {
    use vocabulary::rules::traits::event::Event;
    use vocabulary::rules::traits::hook_event::HookEvent;

    use crate::events;

    use super::hook_restrictions_for;

    #[test]
    fn test_usage() {
        let through_lookup = hook_restrictions_for::<events::OpeningHandAction>();
        let vocabulary_copy = events::OpeningHandAction::restrictions();
        assert_eq!(through_lookup.len(), vocabulary_copy.len());
        for (left, right) in through_lookup.iter().zip(vocabulary_copy.iter()) {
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
