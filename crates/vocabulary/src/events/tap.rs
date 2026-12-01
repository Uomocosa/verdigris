use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Tap {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Tap {
    const ID: terms::EventId = terms::EventId("701.26a/tap");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}

#[cfg(test)]
mod tests {
    use super::Tap;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;
    use bevy::prelude::Entity;

    #[test]
    fn test_usage() {
        let permanent = Entity::PLACEHOLDER;
        let event = Tap {
            permanent,
            cause: terms::EventId("508.1a/declare-attackers"),
        };
        assert_eq!(
            event.arg(Tap::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(Tap::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId(
                "508.1a/declare-attackers"
            )))
        );
        assert_eq!(Tap::ID, terms::EventId("701.26a/tap"));
        assert_eq!(Tap::HOLDER, terms::ArgRef::Arg(Tap::PERMANENT));
        assert_eq!(Tap::restrictions(), Vec::new());
        assert_eq!(Tap::args(), &[Tap::PERMANENT, Tap::CAUSE,]);
    }
}
