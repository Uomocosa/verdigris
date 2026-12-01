use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

use crate::rules;
use crate::rules::traits::event::Event;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Regenerate {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: rules::EventId,
}

impl Event for Regenerate {
    const ID: rules::EventId = rules::EventId("701.19a/regenerate");
    const HOLDER: rules::ArgRef = rules::ArgRef::Arg(Self::PERMANENT);
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::rules;
    use crate::rules::traits::event::Event;
    use crate::rules::traits::event_args::EventArgs;

    use super::Regenerate;

    #[test]
    fn test_usage() {
        let permanent = Entity::PLACEHOLDER;
        let event = Regenerate {
            permanent,
            cause: rules::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(Regenerate::PERMANENT),
            Some(rules::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(Regenerate::CAUSE),
            Some(rules::ArgValue::Event(rules::EventId("608.2/resolve")))
        );
        assert_eq!(Regenerate::ID, rules::EventId("701.19a/regenerate"));
        assert_eq!(
            Regenerate::HOLDER,
            rules::ArgRef::Arg(Regenerate::PERMANENT)
        );
        assert_eq!(Regenerate::restrictions(), Vec::new());
        assert_eq!(
            Regenerate::args(),
            &[Regenerate::PERMANENT, Regenerate::CAUSE,]
        );
    }
}
