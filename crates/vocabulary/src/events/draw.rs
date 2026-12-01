use crate::logic::event::Event;
use crate::terms;
use verdigris_event_derive::EventArgs;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Draw {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub amount: u32,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Draw {
    const ID: terms::EventId = terms::EventId("121.1/draw");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use super::Draw;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;
    use bevy::prelude::Entity;

    #[test]
    fn test_usage() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = Draw {
            player,
            amount: 2,
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(Draw::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(Draw::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(Draw::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(Draw::ID, terms::EventId("121.1/draw"));
        assert_eq!(Draw::HOLDER, terms::ArgRef::Arg(Draw::PLAYER));
        assert_eq!(Draw::restrictions(), Vec::new());
        assert_eq!(Draw::args(), &[Draw::PLAYER, Draw::AMOUNT, Draw::CAUSE,]);
    }
}
