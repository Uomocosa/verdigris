use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use vocabulary_macros::EventArgs;

/// Choice id for picking which revealed cards to cast (701.20a, “you may cast any of those
/// cards”, 702.60a).
pub const CHOOSE_REVEALED_CAST: terms::ChoiceId = terms::ChoiceId("701.20a/reveal-cast");

/// 701.20a To reveal a card, show that card to all players for a brief time.
///
/// An `Attempt` announces the reveal of the top `count` cards of `zone` (`events::RevealTop`);
/// the `Did` carries the cards that were revealed in `revealed`, in library order (empty when
/// there were none). `filter` names the revealed cards the follow-up may pick from; `then` is
/// what happens to the picked cards and the ones that were not picked, applied by the rule
/// that performs the reveal.
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct RevealTop {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub cause: terms::EventId,
    /// The source of the spell or ability whose resolution reveals the cards.
    #[arg]
    pub source: Entity,
    /// The stack object whose resolution performs the reveal (the source when there is none).
    pub spell: Entity,
    pub count: u32,
    pub zone: terms::Zone,
    pub filter: Option<logic::Filter>,
    /// What happens to the picked and unpicked revealed cards, applied once after the pick.
    pub then: Option<Box<logic::Effect>>,
    #[arg]
    pub revealed: Vec<Entity>,
}

impl Event for RevealTop {
    const ID: terms::EventId = terms::EventId("701.20a/reveal-top");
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

    use super::RevealTop;

    #[test]
    fn reveal_top_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = RevealTop {
            player,
            cause: terms::EventId("608.2/resolve"),
            source: Entity::PLACEHOLDER,
            spell: Entity::PLACEHOLDER,
            count: 4,
            zone: LIBRARY.of(YOU).into(),
            filter: None,
            then: None,
            revealed: Vec::new(),
        };
        assert_eq!(
            event.arg(RevealTop::PLAYER),
            Some(crate::logic::ArgValue::Player(player))
        );
        assert_eq!(RevealTop::ID, terms::EventId("701.20a/reveal-top"));
        assert_eq!(RevealTop::HOLDER, terms::ArgRef::Arg(RevealTop::PLAYER));
    }
}
