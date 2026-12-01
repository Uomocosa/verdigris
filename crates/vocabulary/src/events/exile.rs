use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Exile {
    #[arg]
    pub object: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Exile {
    const ID: terms::EventId = terms::EventId("701.13a/exile");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::OBJECT);
}

#[cfg(test)]
mod tests {
    use super::Exile;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;
    use bevy::prelude::Entity;

    #[test]
    fn test_usage() {
        let object = Entity::PLACEHOLDER;
        let event = Exile {
            object,
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(Exile::OBJECT),
            Some(logic::ArgValue::Entity(object))
        );
        assert_eq!(
            event.arg(Exile::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(Exile::ID, terms::EventId("701.13a/exile"));
        assert_eq!(Exile::HOLDER, terms::ArgRef::Arg(Exile::OBJECT));
        assert_eq!(Exile::restrictions(), Vec::new());
        assert_eq!(Exile::args(), &[Exile::OBJECT, Exile::CAUSE,]);
    }
}
