use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use vocabulary_macros::EventArgs;

/// Choice id for choosing the cards to discard (CR 701.9b).
pub const CHOOSE_DISCARDS: terms::ChoiceId = terms::ChoiceId("701.9b/discard");

/// The CR 701.9a discard game action.
#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct Discard {
    #[arg]
    pub cards: Vec<Entity>,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Discard {
    const ID: terms::EventId = terms::EventId("701.9a/discard");
    const HOLDER: terms::ArgRef = Self::CARDS.owner();
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::Discard;

    #[test]
    fn discard_args_are_bound() {
        let card = Entity::PLACEHOLDER;
        let event = Discard {
            cards: vec![card],
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(Discard::CARDS),
            Some(logic::ArgValue::Entities(vec![card]))
        );
        assert_eq!(
            event.arg(Discard::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(Discard::ID, terms::EventId("701.9a/discard"));
        assert_eq!(Discard::HOLDER, Discard::CARDS.owner());
        assert_eq!(Discard::args(), &[Discard::CARDS, Discard::CAUSE,]);
    }
}
