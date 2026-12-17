use crate::logic::event::Event;
use crate::terms;
use verdigris_event_derive::EventArgs;

/// 119.5. If an effect sets a player’s life total to a specific number, the player gains or loses
/// the necessary amount of life to end up with the new total.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct SetLifeTotal {
    #[arg]
    pub player: terms::PlayerId,
    pub total: u32,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for SetLifeTotal {
    const ID: terms::EventId = terms::EventId("119.5/set-life-total");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::RESOLUTION_CAUSE;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::SetLifeTotal;

    #[test]
    fn set_life_total_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = SetLifeTotal {
            player,
            total: 20,
            cause: RESOLUTION_CAUSE,
        };
        assert_eq!(
            event.arg(SetLifeTotal::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(SetLifeTotal::CAUSE),
            Some(logic::ArgValue::Event(RESOLUTION_CAUSE))
        );
        assert_eq!(SetLifeTotal::ID, terms::EventId("119.5/set-life-total"));
        assert_eq!(
            SetLifeTotal::HOLDER,
            terms::ArgRef::Arg(SetLifeTotal::PLAYER)
        );
        assert_eq!(
            SetLifeTotal::args(),
            &[SetLifeTotal::PLAYER, SetLifeTotal::CAUSE]
        );
    }
}
