use crate::logic::event::Event;
use crate::terms;

use verdigris_event_derive::EventArgs;

/// The CR 119.3 game action of a player gaining life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct GainLife {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub amount: u32,
}

impl Event for GainLife {
    const ID: terms::EventId = terms::EventId("119.3/gain-life");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::GainLife;

    #[test]
    fn gain_life_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = GainLife { player, amount: 2 };
        assert_eq!(
            event.arg(GainLife::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(GainLife::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(GainLife::ID, terms::EventId("119.3/gain-life"));
        assert_eq!(GainLife::HOLDER, terms::ArgRef::Arg(GainLife::PLAYER));
        assert_eq!(GainLife::args(), &[GainLife::PLAYER, GainLife::AMOUNT,]);
    }
}
