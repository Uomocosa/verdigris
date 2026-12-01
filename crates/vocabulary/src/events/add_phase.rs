use crate::logic;
use verdigris_event_derive::EventArgs;

use crate::players;
use crate::rules;
use crate::rules::traits::event::Event;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct AddPhase {
    #[arg]
    pub player: players::PlayerId,
    pub phase: logic::Phase,
}

impl Event for AddPhase {
    const ID: rules::EventId = rules::EventId("500.8/add-phase");
    const HOLDER: rules::ArgRef = rules::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic;

    use crate::players;
    use crate::rules;
    use crate::rules::traits::event::Event;
    use bevy::prelude::Entity;

    use crate::rules::traits::event_args::EventArgs;

    use super::AddPhase;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::PLACEHOLDER);
        let event = AddPhase {
            player,
            phase: logic::Phase::Beginning,
        };
        assert_eq!(
            event.arg(AddPhase::PLAYER),
            Some(rules::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(AddPhase::PLAYER),
            Some(rules::ArgValue::Player(player))
        );
        assert_eq!(AddPhase::ID, rules::EventId("500.8/add-phase"));
        assert_eq!(AddPhase::HOLDER, rules::ArgRef::Arg(AddPhase::PLAYER));
        assert_eq!(AddPhase::restrictions(), Vec::new());
        assert_eq!(event.phase, logic::Phase::Beginning);
        assert_eq!(AddPhase::args(), &[AddPhase::PLAYER]);
    }
}
