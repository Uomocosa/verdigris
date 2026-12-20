use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 708.2a game action of turning a permanent face down.
///
/// `characteristics` is not an `#[arg]`: the listed characteristics are the spell's own words, not
/// a value a restriction, replacement or trigger reads by name (compare `PutCounters::kind`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct TurnFaceDown {
    #[arg]
    pub permanent: Entity,
    pub characteristics: terms::FaceDownCharacteristics,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for TurnFaceDown {
    const ID: terms::EventId = terms::EventId("708.2a/turn-face-down");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::TurnFaceDown;

    #[test]
    fn turn_face_down_args_are_bound() {
        let permanent = Entity::PLACEHOLDER;
        let event = TurnFaceDown {
            permanent,
            characteristics: terms::FaceDownCharacteristics::default(),
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(TurnFaceDown::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(TurnFaceDown::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(TurnFaceDown::ID, terms::EventId("708.2a/turn-face-down"));
        assert_eq!(
            TurnFaceDown::HOLDER,
            terms::ArgRef::Arg(TurnFaceDown::PERMANENT)
        );
        assert_eq!(
            TurnFaceDown::args(),
            &[TurnFaceDown::PERMANENT, TurnFaceDown::CAUSE,]
        );
    }
}
