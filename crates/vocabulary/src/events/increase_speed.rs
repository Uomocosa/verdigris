use verdigris_event_derive::EventArgs;

use crate::logic::event::Event;
use crate::terms;

/// 702.179c If a player has no speed and they are instructed to increase their speed by a certain
/// value, their speed becomes that value.
///
/// Increasing a player's speed (702.179): by `amount`, or to `amount` when the player has no
/// speed yet. The performer is `r702_179d_speed_increases`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct IncreaseSpeed {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub amount: u32,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for IncreaseSpeed {
    const ID: terms::EventId = terms::EventId("702.179/increase-speed");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;
    use bevy::prelude::Entity;

    use super::IncreaseSpeed;

    #[test]
    fn test_usage() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = IncreaseSpeed {
            player,
            amount: 1,
            cause: terms::EventId("702.179d/speed-increases"),
        };
        assert_eq!(
            event.arg(IncreaseSpeed::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(IncreaseSpeed::ID, terms::EventId("702.179/increase-speed"));
        assert_eq!(
            IncreaseSpeed::HOLDER,
            terms::ArgRef::Arg(IncreaseSpeed::PLAYER)
        );
    }
}
