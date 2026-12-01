use crate::HAND;
use crate::card_text;
use crate::events;
use crate::terms;

pub fn event_restrictions() -> Vec<terms::Restriction> {
    vec![
        events::cast::PRIORITY.restriction(card_text::has_priority(events::Cast::CASTER)),
        events::cast::FROM_HAND
            .restriction(card_text::in_zone(HAND, events::Cast::CASTER).of(events::Cast::SPELL)),
        events::cast::OWNS.restriction(
            card_text::points_to::<terms::Owner>(events::Cast::CASTER).of(events::Cast::SPELL),
        ),
        events::cast::NOT_A_LAND
            .restriction((!card_text::card_type(terms::CardType::Land)).of(events::Cast::SPELL))
            .unwaivable(),
        events::cast::TIMING.restriction(
            card_text::card_type(terms::CardType::Instant).of(events::Cast::SPELL)
                | (card_text::main_phase()
                    & card_text::stack_empty()
                    & card_text::active_player(events::Cast::CASTER)),
        ),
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
        assert_eq!(restrictions.len(), 5);
        assert_eq!(restrictions[0].id, events::cast::PRIORITY);
        assert_eq!(
            restrictions[0].condition,
            card_text::has_priority(events::Cast::CASTER)
        );
        assert_eq!(restrictions[1].id, events::cast::FROM_HAND);
        assert_eq!(
            restrictions[1].condition,
            card_text::in_zone(HAND, events::Cast::CASTER).of(events::Cast::SPELL)
        );
        assert_eq!(restrictions[2].id, events::cast::OWNS);
        assert_eq!(
            restrictions[2].condition,
            card_text::points_to::<terms::Owner>(events::Cast::CASTER).of(events::Cast::SPELL)
        );
        assert_eq!(restrictions[3].id, events::cast::NOT_A_LAND);
        assert_eq!(
            restrictions[3].condition,
            (!card_text::card_type(terms::CardType::Land)).of(events::Cast::SPELL)
        );
        assert!(restrictions[3].unwaivable);
        assert_eq!(restrictions[4].id, events::cast::TIMING);
        assert_eq!(
            restrictions[4].condition,
            card_text::card_type(terms::CardType::Instant).of(events::Cast::SPELL)
                | (card_text::main_phase()
                    & card_text::stack_empty()
                    & card_text::active_player(events::Cast::CASTER))
        );
    }
}
