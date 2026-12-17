use crate::logic::event::Event;
use crate::terms;

use verdigris_event_derive::EventArgs;

/// The CR 104.3 event of a player losing the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct LoseGame {
    #[arg]
    pub player: terms::PlayerId,
}

#[rustfmt::skip]
impl Event for LoseGame {
    const ID: terms::EventId = terms::EventId("104.3/lose-game");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::LoseGame;

    #[test]
    fn lose_game_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = LoseGame { player };
        assert_eq!(
            event.arg(LoseGame::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(LoseGame::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(LoseGame::ID, terms::EventId("104.3/lose-game"));
        assert_eq!(LoseGame::HOLDER, terms::ArgRef::Arg(LoseGame::PLAYER));
        assert_eq!(LoseGame::args(), &[LoseGame::PLAYER]);
    }
}
