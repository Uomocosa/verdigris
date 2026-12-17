use crate::logic::event::Event;
use crate::terms;

use verdigris_event_derive::EventArgs;

/// The CR 104.2 event of a player winning the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct WinGame {
    #[arg]
    pub player: terms::PlayerId,
}

#[rustfmt::skip]
impl Event for WinGame {
    const ID: terms::EventId = terms::EventId("104.2/win-game");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::WinGame;

    #[test]
    fn win_game_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = WinGame { player };
        assert_eq!(
            event.arg(WinGame::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(WinGame::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(WinGame::ID, terms::EventId("104.2/win-game"));
        assert_eq!(WinGame::HOLDER, terms::ArgRef::Arg(WinGame::PLAYER));
        assert_eq!(WinGame::args(), &[WinGame::PLAYER]);
    }
}
