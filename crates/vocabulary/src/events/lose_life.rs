use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use vocabulary_macros::EventArgs;

/// The CR 119.3 game action of a player losing life.
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct LoseLife {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub amount: u32,
    /// The stack object whose resolution loses the life (the source when there is none).
    pub spell: Entity,
    /// The source of the spell or ability whose resolution loses the life.
    pub source: Entity,
    /// The controller of that spell or ability: who a following effect's “you” names.
    pub controller: terms::PlayerId,
    /// Why the life is lost: the producing event's id, as `cause` on other events.
    pub cause: terms::EventId,
    /// What follows the loss, applied by the rule that performs the loss once the life is
    /// lost, with `Amount::LifeLostByPreviousEffect` reading the total lost this way
    /// (702.101a). `None` for a loss nothing follows.
    pub then: Option<Box<logic::Effect>>,
}

impl LoseLife {
    /// A loss of life nothing follows: no stack object performs it and no follow-up is held.
    #[must_use]
    pub const fn by(player: terms::PlayerId, amount: u32) -> Self {
        Self {
            player,
            amount,
            spell: Entity::PLACEHOLDER,
            source: Entity::PLACEHOLDER,
            controller: player,
            cause: Self::ID,
            then: None,
        }
    }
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
        let event = LoseLife {
            player,
            amount: 2,
            spell: Entity::PLACEHOLDER,
            source: Entity::PLACEHOLDER,
            controller: player,
            cause: terms::EventId("702.101a/extort"),
            then: None,
        };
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
