use crate::HAND;
use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

pub fn hook_event_restrictions() -> Vec<terms::Restriction> {
    vec![
        events::opening_hand_action::FROM_OPENING_HAND.restriction(
            card_text::in_zone(HAND, logic::Hooked::<events::OpeningHandAction>::PLAYER)
                .of(logic::Hooked::<events::OpeningHandAction>::CARD),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;

    use crate::HAND;
    use crate::events;

    use super::hook_event_restrictions;

    #[test]
    fn test_usage() {
        let restrictions = hook_event_restrictions();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(
            restrictions[0].id,
            events::opening_hand_action::FROM_OPENING_HAND
        );
        assert_eq!(
            restrictions[0].condition,
            card_text::in_zone(HAND, logic::Hooked::<events::OpeningHandAction>::PLAYER,)
                .of(logic::Hooked::<events::OpeningHandAction>::CARD)
        );
    }
}
