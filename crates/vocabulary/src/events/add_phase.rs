use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use verdigris_event_derive::EventArgs;

/// A player adding an extra phase to the turn (CR 500.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct AddPhase {
    #[arg]
    pub player: terms::PlayerId,
    pub phase: logic::Phase,
}

impl Event for AddPhase {
    const ID: terms::EventId = terms::EventId("500.8/add-phase");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::AddPhase;

    #[test]
    fn add_phase_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = AddPhase {
            player,
            phase: logic::Phase::Beginning,
        };
        assert_eq!(
            event.arg(AddPhase::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(AddPhase::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(AddPhase::ID, terms::EventId("500.8/add-phase"));
        assert_eq!(AddPhase::HOLDER, terms::ArgRef::Arg(AddPhase::PLAYER));
        assert_eq!(event.phase, logic::Phase::Beginning);
        assert_eq!(AddPhase::args(), &[AddPhase::PLAYER]);
    }
}
