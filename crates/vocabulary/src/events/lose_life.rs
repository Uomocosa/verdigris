use crate::logic::event::Event;
use crate::terms;

use verdigris_event_derive::EventArgs;

/// The CR 119.3 game action of a player losing life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct LoseLife {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub amount: u32,
}

impl Event for LoseLife {
    const ID: terms::EventId = terms::EventId("119.3/lose-life");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::LoseLife;

    #[test]
    fn lose_life_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = LoseLife { player, amount: 2 };
        assert_eq!(
            event.arg(LoseLife::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(LoseLife::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(LoseLife::ID, terms::EventId("119.3/lose-life"));
        assert_eq!(LoseLife::HOLDER, terms::ArgRef::Arg(LoseLife::PLAYER));
        assert_eq!(LoseLife::args(), &[LoseLife::PLAYER, LoseLife::AMOUNT,]);
    }
}
