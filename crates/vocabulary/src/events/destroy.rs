use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Destroy {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Destroy {
    const ID: terms::EventId = terms::EventId("701.8a/destroy");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}

#[cfg(test)]
mod tests {
    use super::Destroy;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;
    use bevy::prelude::Entity;

    #[test]
    fn test_usage() {
        let permanent = Entity::PLACEHOLDER;
        let event = Destroy {
            permanent,
            cause: terms::EventId("704.5g/lethal-damage"),
        };
        assert_eq!(
            event.arg(Destroy::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(Destroy::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId(
                "704.5g/lethal-damage"
            )))
        );
        assert_eq!(Destroy::ID, terms::EventId("701.8a/destroy"));
        assert_eq!(Destroy::HOLDER, terms::ArgRef::Arg(Destroy::PERMANENT));
        assert_eq!(Destroy::restrictions(), Vec::new());
        assert_eq!(Destroy::args(), &[Destroy::PERMANENT, Destroy::CAUSE,]);
    }
}
