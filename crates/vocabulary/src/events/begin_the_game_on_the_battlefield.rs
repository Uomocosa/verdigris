use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 103.6a event of a card beginning the game on the battlefield.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct BeginTheGameOnTheBattlefield {
    #[arg]
    pub card: Entity,
}

impl Event for BeginTheGameOnTheBattlefield {
    const ID: terms::EventId = terms::EventId("103.6a/begin-the-game-on-the-battlefield");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::CARD);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::BeginTheGameOnTheBattlefield;

    #[test]
    fn begin_the_game_on_the_battlefield_args_are_bound() {
        let card = Entity::PLACEHOLDER;
        let event = BeginTheGameOnTheBattlefield { card };
        assert_eq!(
            event.arg(BeginTheGameOnTheBattlefield::CARD),
            Some(logic::ArgValue::Entity(card))
        );
        assert_eq!(
            BeginTheGameOnTheBattlefield::ID,
            terms::EventId("103.6a/begin-the-game-on-the-battlefield")
        );
        assert_eq!(
            BeginTheGameOnTheBattlefield::HOLDER,
            terms::ArgRef::Arg(BeginTheGameOnTheBattlefield::CARD)
        );
        assert_eq!(
            BeginTheGameOnTheBattlefield::args(),
            &[BeginTheGameOnTheBattlefield::CARD,]
        );
    }
}
