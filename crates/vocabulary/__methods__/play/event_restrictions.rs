use crate::HAND;
use crate::card_text;
use crate::events;
use crate::terms;

pub fn event_restrictions() -> Vec<terms::Restriction> {
    vec![
        events::play::PRIORITY.restriction(card_text::has_priority(events::Play::PLAYER)),
        events::play::LAND_CARD
            .restriction(card_text::card_type(terms::CardType::Land).of(events::Play::CARD)),
        events::play::FROM_HAND
            .restriction(card_text::in_zone(HAND, events::Play::PLAYER).of(events::Play::CARD)),
        events::play::MAIN_PHASE.restriction(card_text::main_phase()),
        events::play::EMPTY_STACK.restriction(card_text::stack_empty()),
        events::play::OWNS.restriction(
            card_text::points_to::<terms::Owner>(events::Play::PLAYER).of(events::Play::CARD),
        ),
        events::play::OWN_TURN
            .restriction(card_text::active_player(events::Play::PLAYER))
            .unwaivable(),
        events::play::LAND_PLAYS.restriction(card_text::land_play_available(events::Play::PLAYER)),
    ]
}

#[cfg(test)]
mod tests {
    use crate::card_text;

    use crate::terms;

    use crate::HAND;
    use crate::events;

    use super::event_restrictions;

    #[test]
    fn test_usage() {
        let restrictions = event_restrictions();
        assert_eq!(restrictions.len(), 8);
        assert_eq!(restrictions[0].id, events::play::PRIORITY);
        assert_eq!(
            restrictions[0].condition,
            card_text::has_priority(events::Play::PLAYER)
        );
        assert_eq!(restrictions[1].id, events::play::LAND_CARD);
        assert_eq!(
            restrictions[1].condition,
            card_text::card_type(terms::CardType::Land).of(events::Play::CARD)
        );
        assert_eq!(restrictions[2].id, events::play::FROM_HAND);
        assert_eq!(
            restrictions[2].condition,
            card_text::in_zone(HAND, events::Play::PLAYER).of(events::Play::CARD)
        );
        assert_eq!(restrictions[3].id, events::play::MAIN_PHASE);
        assert_eq!(restrictions[3].condition, card_text::main_phase());
        assert_eq!(restrictions[4].id, events::play::EMPTY_STACK);
        assert_eq!(restrictions[4].condition, card_text::stack_empty());
        assert_eq!(restrictions[5].id, events::play::OWNS);
        assert_eq!(
            restrictions[5].condition,
            card_text::points_to::<terms::Owner>(events::Play::PLAYER).of(events::Play::CARD)
        );
        assert_eq!(restrictions[6].id, events::play::OWN_TURN);
        assert_eq!(
            restrictions[6].condition,
            card_text::active_player(events::Play::PLAYER)
        );
        assert!(restrictions[6].unwaivable);
        assert_eq!(restrictions[7].id, events::play::LAND_PLAYS);
        assert_eq!(
            restrictions[7].condition,
            card_text::land_play_available(events::Play::PLAYER)
        );
        assert!(!restrictions[7].unwaivable);
    }
}
