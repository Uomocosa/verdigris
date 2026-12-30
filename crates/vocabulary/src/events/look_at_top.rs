use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use vocabulary_macros::EventArgs;

/// Choice id for picking one of the looked-at cards (701.20e, “one of them”).
pub const CHOOSE_LOOKED_AT_CARDS: terms::ChoiceId = terms::ChoiceId("701.20e/look");

/// 701.20e Some effects instruct a player to look at one or more cards.
///
/// An `Attempt` announces the look; the `Did` carries the cards that were looked at in `looked`,
/// in the order they were looked at (empty when there were none).
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct LookAtTop {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub cause: terms::EventId,
    /// The source of the spell or ability whose resolution looks at the cards.
    #[arg]
    pub source: Entity,
    /// The stack object whose resolution performs the look (the source when there is none).
    pub spell: Entity,
    pub count: u32,
    pub zone: terms::Zone,
    /// What happens to the picked card and the rest, applied once after the pick.
    pub then: Option<Box<logic::Effect>>,
    /// 607.1: the linked pair of the ability performing the look, carried to the follow-up
    /// (the stack ability is gone by the time the pick is answered).
    pub pair: Option<terms::LinkPair>,
    #[arg]
    pub looked: Vec<Entity>,
}

impl Event for LookAtTop {
    const ID: terms::EventId = terms::EventId("701.20e/look-at-top");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::LIBRARY;
    use crate::YOU;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::LookAtTop;

    #[test]
    fn look_at_top_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = LookAtTop {
            player,
            cause: terms::EventId("608.2/resolve"),
            source: Entity::PLACEHOLDER,
            spell: Entity::PLACEHOLDER,
            count: 4,
            zone: LIBRARY.of(YOU).into(),
            then: None,
            pair: None,
            looked: Vec::new(),
        };
        assert_eq!(
            event.arg(LookAtTop::PLAYER),
            Some(crate::logic::ArgValue::Player(player))
        );
        assert_eq!(LookAtTop::ID, terms::EventId("701.20e/look-at-top"));
        assert_eq!(LookAtTop::HOLDER, terms::ArgRef::Arg(LookAtTop::PLAYER));
    }
}
