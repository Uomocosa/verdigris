use crate::logic::event::Event;
use crate::terms;

use verdigris_event_derive::EventArgs;

/// 701.51b To open an Attraction, move the top card of your Attraction deck off the Attraction
/// deck, turn it face up, and put it onto the battlefield under your control.
///
/// The performing rule (`r701_51a_r701_51b_r701_51c_open_attraction`) moves the top card of the
/// player's Attraction deck (the command zone, 717.2) onto the battlefield under their control,
/// with this event as the move's cause, so 701.51c's “whenever a player opens an Attraction”
/// triggers read the move. An `Attempt` with an empty Attraction deck moves nothing and
/// writes no `Did`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct OpenAttraction {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for OpenAttraction {
    const ID: terms::EventId = terms::EventId("701.51/open-attraction");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::OpenAttraction;

    #[test]
    fn open_attraction_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = OpenAttraction {
            player,
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(OpenAttraction::PLAYER),
            Some(crate::logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(OpenAttraction::CAUSE),
            Some(crate::logic::ArgValue::Event(terms::EventId(
                "608.2/resolve"
            )))
        );
        assert_eq!(OpenAttraction::ID, terms::EventId("701.51/open-attraction"));
        assert_eq!(
            OpenAttraction::HOLDER,
            terms::ArgRef::Arg(OpenAttraction::PLAYER)
        );
        assert_eq!(
            OpenAttraction::args(),
            &[OpenAttraction::PLAYER, OpenAttraction::CAUSE]
        );
    }
}
