use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

use crate::rules;
use crate::rules::traits::event::Event;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct RegenerationApplied {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: rules::EventId,
}

impl Event for RegenerationApplied {
    const ID: rules::EventId = rules::EventId("701.19a/regeneration-applied");
    const HOLDER: rules::ArgRef = rules::ArgRef::Arg(Self::PERMANENT);
}

#[cfg(test)]
mod tests {
    use crate::rules;
    use crate::rules::traits::event::Event;
    use bevy::prelude::Entity;

    use crate::rules::traits::event_args::EventArgs;

    use super::RegenerationApplied;

    #[test]
    fn test_usage() {
        let permanent = Entity::PLACEHOLDER;
        let event = RegenerationApplied {
            permanent,
            cause: rules::EventId("701.8a/destroy"),
        };
        assert_eq!(
            event.arg(RegenerationApplied::PERMANENT),
            Some(rules::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(RegenerationApplied::CAUSE),
            Some(rules::ArgValue::Event(rules::EventId("701.8a/destroy")))
        );
        assert_eq!(
            RegenerationApplied::ID,
            rules::EventId("701.19a/regeneration-applied")
        );
        assert_eq!(
            RegenerationApplied::HOLDER,
            rules::ArgRef::Arg(RegenerationApplied::PERMANENT)
        );
        assert_eq!(RegenerationApplied::restrictions(), Vec::new());
        assert_eq!(
            RegenerationApplied::args(),
            &[RegenerationApplied::PERMANENT, RegenerationApplied::CAUSE,]
        );
    }
}
