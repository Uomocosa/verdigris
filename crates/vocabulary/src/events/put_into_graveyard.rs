use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct PutIntoGraveyard {
    #[arg]
    pub object: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for PutIntoGraveyard {
    const ID: terms::EventId = terms::EventId("404.1/put-into-graveyard");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::OBJECT);
}

#[cfg(test)]
mod tests {
    use super::PutIntoGraveyard;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;
    use bevy::prelude::Entity;

    #[test]
    fn test_usage() {
        let object = Entity::PLACEHOLDER;
        let event = PutIntoGraveyard {
            object,
            cause: terms::EventId("701.8a/destroy"),
        };
        assert_eq!(
            event.arg(PutIntoGraveyard::OBJECT),
            Some(logic::ArgValue::Entity(object))
        );
        assert_eq!(
            event.arg(PutIntoGraveyard::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("701.8a/destroy")))
        );
        assert_eq!(
            PutIntoGraveyard::ID,
            terms::EventId("404.1/put-into-graveyard")
        );
        assert_eq!(
            PutIntoGraveyard::HOLDER,
            terms::ArgRef::Arg(PutIntoGraveyard::OBJECT)
        );
        assert_eq!(PutIntoGraveyard::restrictions(), Vec::new());
        assert_eq!(
            PutIntoGraveyard::args(),
            &[PutIntoGraveyard::OBJECT, PutIntoGraveyard::CAUSE,]
        );
    }
}
