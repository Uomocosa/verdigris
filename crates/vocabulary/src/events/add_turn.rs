use crate::logic::event::Event;
use crate::terms;

use verdigris_event_derive::EventArgs;

/// A player adding an extra turn, with the event that caused it (CR 500.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct AddTurn {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for AddTurn {
    const ID: terms::EventId = terms::EventId("500.7/add-turn");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::AddTurn;

    #[test]
    fn add_turn_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = AddTurn {
            player,
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(AddTurn::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(AddTurn::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(AddTurn::ID, terms::EventId("500.7/add-turn"));
        assert_eq!(AddTurn::HOLDER, terms::ArgRef::Arg(AddTurn::PLAYER));
        assert_eq!(event.cause, terms::EventId("608.2/resolve"));
        assert_eq!(AddTurn::args(), &[AddTurn::PLAYER, AddTurn::CAUSE]);
    }
}
