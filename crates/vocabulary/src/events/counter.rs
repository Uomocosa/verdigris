use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Counter {
    #[arg]
    pub spell: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Counter {
    const ID: terms::EventId = terms::EventId("701.6a/counter");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::SPELL);
}

#[cfg(test)]
mod tests {
    use super::Counter;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;
    use bevy::prelude::Entity;

    #[test]
    fn test_usage() {
        let spell = Entity::PLACEHOLDER;
        let event = Counter {
            spell,
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(Counter::SPELL),
            Some(logic::ArgValue::Entity(spell))
        );
        assert_eq!(
            event.arg(Counter::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(Counter::ID, terms::EventId("701.6a/counter"));
        assert_eq!(Counter::HOLDER, terms::ArgRef::Arg(Counter::SPELL));
        assert_eq!(Counter::restrictions(), Vec::new());
        assert_eq!(Counter::args(), &[Counter::SPELL, Counter::CAUSE,]);
    }
}
