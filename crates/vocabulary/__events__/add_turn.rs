use verdigris_event_derive::EventArgs;

use crate::players;
use crate::rules;
use crate::rules::traits::event::Event;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct AddTurn {
    #[arg]
    pub player: players::PlayerId,
    #[arg]
    pub cause: rules::EventId,
}

impl Event for AddTurn {
    const ID: rules::EventId = rules::EventId("500.7/add-turn");
    const HOLDER: rules::ArgRef = rules::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::players;
    use crate::rules;
    use crate::rules::traits::event::Event;
    use crate::rules::traits::event_args::EventArgs;

    use super::AddTurn;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::PLACEHOLDER);
        let event = AddTurn {
            player,
            cause: rules::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(AddTurn::PLAYER),
            Some(rules::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(AddTurn::CAUSE),
            Some(rules::ArgValue::Event(rules::EventId("608.2/resolve")))
        );
        assert_eq!(AddTurn::ID, rules::EventId("500.7/add-turn"));
        assert_eq!(AddTurn::HOLDER, rules::ArgRef::Arg(AddTurn::PLAYER));
        assert_eq!(AddTurn::restrictions(), Vec::new());
        assert_eq!(event.cause, rules::EventId("608.2/resolve"));
        assert_eq!(AddTurn::args(), &[AddTurn::PLAYER, AddTurn::CAUSE]);
    }
}
