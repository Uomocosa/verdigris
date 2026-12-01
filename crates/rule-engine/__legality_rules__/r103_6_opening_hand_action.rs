use crate::HAND;
use crate::events;
use crate::rules;

/// 103.6. Some cards allow a player to take actions with them from their opening hand. Once
/// the mulligan process (see rule 103.5) is complete, the starting player may take any such
/// actions in any order. Then each other player in turn order may do the same.
pub fn r103_6_opening_hand_action() -> Vec<rules::Restriction> {
    vec![
        events::opening_hand_action::NOT_IN_OPENING_HAND.restriction(
            rules::in_zone(HAND, rules::Hooked::<events::OpeningHandAction>::PLAYER)
                .of(rules::Hooked::<events::OpeningHandAction>::CARD),
        ),
    ]
}
