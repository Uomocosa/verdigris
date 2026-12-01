use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct RegenerationApplied {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for RegenerationApplied {
    const ID: terms::EventId = terms::EventId("701.19a/regeneration-applied");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}

#[cfg(test)]
mod tests {
    use super::RegenerationApplied;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;
    use bevy::prelude::Entity;

    #[test]
    fn test_usage() {
        let permanent = Entity::PLACEHOLDER;
        let event = RegenerationApplied {
            permanent,
            cause: terms::EventId("701.8a/destroy"),
        };
        assert_eq!(
            event.arg(RegenerationApplied::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(RegenerationApplied::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("701.8a/destroy")))
        );
        assert_eq!(
            RegenerationApplied::ID,
            terms::EventId("701.19a/regeneration-applied")
        );
        assert_eq!(
            RegenerationApplied::HOLDER,
            terms::ArgRef::Arg(RegenerationApplied::PERMANENT)
        );
        assert_eq!(RegenerationApplied::restrictions(), Vec::new());
        assert_eq!(
            RegenerationApplied::args(),
            &[RegenerationApplied::PERMANENT, RegenerationApplied::CAUSE,]
        );
    }
}
