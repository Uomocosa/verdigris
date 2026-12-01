use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Regenerate {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Regenerate {
    const ID: terms::EventId = terms::EventId("701.19a/regenerate");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}

#[cfg(test)]
mod tests {
    use super::Regenerate;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;
    use bevy::prelude::Entity;

    #[test]
    fn test_usage() {
        let permanent = Entity::PLACEHOLDER;
        let event = Regenerate {
            permanent,
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(Regenerate::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(Regenerate::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(Regenerate::ID, terms::EventId("701.19a/regenerate"));
        assert_eq!(
            Regenerate::HOLDER,
            terms::ArgRef::Arg(Regenerate::PERMANENT)
        );
        assert_eq!(Regenerate::restrictions(), Vec::new());
        assert_eq!(
            Regenerate::args(),
            &[Regenerate::PERMANENT, Regenerate::CAUSE,]
        );
    }
}
