use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Restriction: the player does not have priority (CR 116.2b).
pub const NO_PRIORITY: logic::RestrictionId = logic::RestrictionId::rule("116.2b/no-priority");
/// Restriction: the permanent is not controlled by the player (CR 702.37e).
pub const NOT_CONTROLLED: logic::RestrictionId =
    logic::RestrictionId::rule("702.37e/not-controlled");
/// Restriction: the permanent is not face down (CR 702.37e).
pub const NOT_FACE_DOWN: logic::RestrictionId = logic::RestrictionId::rule("702.37e/not-face-down");
/// Restriction: the permanent would have no morph cost if it were face up (CR 702.37e).
pub const NO_MORPH_COST: logic::RestrictionId = logic::RestrictionId::rule("702.37e/no-morph-cost");
/// Restriction: the object is not a permanent (CR 708.7).
pub const NOT_A_PERMANENT: logic::RestrictionId =
    logic::RestrictionId::rule("708.7/not-a-permanent");
/// Restriction: the morph cost cannot be paid (CR 702.37e).
pub const CANNOT_PAY: logic::RestrictionId = logic::RestrictionId::rule("702.37e/cannot-pay");
/// Restriction: the player does not have priority (CR 116.2j, turning a face-down conspiracy
/// card face up).
pub const CONSPIRACY_NO_PRIORITY: logic::RestrictionId =
    logic::RestrictionId::rule("116.2j/no-priority");
/// Restriction: the card is not a face-down conspiracy card in the player’s command zone
/// (CR 116.2j).
pub const NOT_FACE_DOWN_CONSPIRACY: logic::RestrictionId =
    logic::RestrictionId::rule("116.2j/not-face-down-conspiracy");
/// Restriction: the player does not own the conspiracy card (CR 116.2j; 905.5: the controller
/// of a conspiracy card is its owner).
pub const NOT_OWNED_CONSPIRACY: logic::RestrictionId =
    logic::RestrictionId::rule("116.2j/not-owned-conspiracy");

/// The CR 708.8 game action of turning a face-down permanent face up.
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct TurnFaceUp {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
    /// 708.11/614.1e counters already belonging to the turn-up (compared `MoveToZone::counters`
    /// for entering): applied while being turned face up, before `Did<TurnFaceUp>`.
    pub counters: Vec<terms::CounterAmount>,
}

impl Event for TurnFaceUp {
    const ID: terms::EventId = terms::EventId("708.8/turn-face-up");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::TurnFaceUp;

    #[test]
    fn turn_face_up_args_are_bound() {
        let permanent = Entity::PLACEHOLDER;
        let event = TurnFaceUp {
            permanent,
            cause: terms::EventId("702.37e/turn-face-up"),
            counters: Vec::new(),
        };
        assert_eq!(
            event.arg(TurnFaceUp::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(TurnFaceUp::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId(
                "702.37e/turn-face-up"
            )))
        );
        assert_eq!(TurnFaceUp::ID, terms::EventId("708.8/turn-face-up"));
        assert_eq!(
            TurnFaceUp::HOLDER,
            terms::ArgRef::Arg(TurnFaceUp::PERMANENT)
        );
        assert_eq!(
            TurnFaceUp::args(),
            &[TurnFaceUp::PERMANENT, TurnFaceUp::CAUSE,]
        );
    }
}
