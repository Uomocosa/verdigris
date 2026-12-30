use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use vocabulary_macros::EventArgs;

/// Choice id for choosing which cards a search finds (CR 701.23a).
pub const CHOOSE_SEARCHED_CARDS: terms::ChoiceId = terms::ChoiceId("701.23/search");

/// The CR 701.23 search action. An `Attempt` announces the search; the `Did` carries the cards
/// the search found in `found` (empty while the search is only announced).
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct Search {
    #[arg]
    pub player: terms::PlayerId,
    #[arg]
    pub cause: terms::EventId,
    /// The source of the spell or ability whose resolution performs the search.
    #[arg]
    pub source: Entity,
    /// The stack object whose resolution performs the search (the source when there is none).
    pub spell: Entity,
    pub count: u32,
    pub filter: logic::Filter,
    /// The zone being searched, as the effect names it (for example 702.29e “your library”).
    pub zone: terms::Zone,
    /// What happens to the found cards (for example 702.29e “put it into your hand”): applied
    /// once, with every found card, by the search that found them.
    pub then: Option<Box<logic::Effect>>,
    #[arg]
    pub found: Vec<Entity>,
}

impl Event for Search {
    const ID: terms::EventId = terms::EventId("701.23/search");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::LIBRARY;
    use crate::YOU;
    use crate::card_text;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::Search;

    #[test]
    fn search_args_are_bound() {
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let found_card = Entity::from_raw_u32(1).unwrap();
        let event = Search {
            player,
            cause: terms::EventId("608.2/resolve"),
            source: Entity::PLACEHOLDER,
            spell: Entity::PLACEHOLDER,
            count: 1,
            filter: card_text::card(),
            zone: LIBRARY.of(YOU).into(),
            then: None,
            found: vec![found_card],
        };
        assert_eq!(
            event.arg(Search::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(Search::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(
            event.arg(Search::FOUND),
            Some(logic::ArgValue::Entities(vec![found_card]))
        );
        assert_eq!(Search::ID, terms::EventId("701.23/search"));
        assert_eq!(Search::HOLDER, terms::ArgRef::Arg(Search::PLAYER));
        assert_eq!(
            super::CHOOSE_SEARCHED_CARDS,
            terms::ChoiceId("701.23/search")
        );
    }
}
