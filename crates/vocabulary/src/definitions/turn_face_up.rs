use crate::prelude::*;

/// 708.8
///
/// As a face-down permanent is turned face up, its copiable values revert to its normal
/// copiable values. Any effects that have been applied to the face-down permanent still apply to
/// the face-up permanent. Any abilities relating to the permanent entering the battlefield don’t
/// trigger and don’t have any effect, because the permanent has already entered the battlefield.
pub const TURN_FACE_UP: logic::Definition<events::TurnFaceUp> = logic::Definition::new(ID, default);

const ID: terms::DefinitionId = terms::DefinitionId("708.8/turn-face-up");

const fn default() -> logic::Definition {
    logic::Definition::event_by::<events::TurnFaceUp>(events::TurnFaceUp::PERMANENT)
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    use super::TURN_FACE_UP;
    use super::default;

    #[test]
    fn test_usage() {
        assert_eq!(
            TURN_FACE_UP.named(),
            Some(logic::DefinitionRef {
                id: terms::DefinitionId("708.8/turn-face-up"),
                meaning: Box::new(logic::Condition::from(default())),
            })
        );
        assert_eq!(
            default().condition(),
            logic::Condition::EventIs(
                events::TurnFaceUp::ID,
                terms::ArgRef::Arg(events::TurnFaceUp::PERMANENT)
            )
        );
    }
}
