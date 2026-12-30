use crate::logic::event::Event;
use crate::terms;

use vocabulary_macros::EventArgs;

/// The CR 701.17a mill game action.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs, serde::Serialize, serde::Deserialize,
)]
pub struct Mill {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub amount: u32,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Mill {
    const ID: terms::EventId = terms::EventId("701.17a/mill");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::Mill;

    #[test]
    fn mill_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = Mill {
            player,
            amount: 2,
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(Mill::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(Mill::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(Mill::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(Mill::ID, terms::EventId("701.17a/mill"));
        assert_eq!(Mill::HOLDER, terms::ArgRef::Arg(Mill::PLAYER));
        assert_eq!(Mill::args(), &[Mill::PLAYER, Mill::AMOUNT, Mill::CAUSE,]);
    }
}
