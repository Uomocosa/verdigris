use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

use crate::rules;
use crate::rules::traits::event::Event;

#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct DeclareBlockers {
    #[arg]
    pub blockers: Vec<Entity>,
}

impl Event for DeclareBlockers {
    const ID: rules::EventId = rules::EventId("509.1a/declare-blockers");
    const HOLDER: rules::ArgRef = rules::ArgRef::Arg(Self::BLOCKERS);
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::events;
    use crate::rules;
    use crate::rules::traits::event::Event;
    use crate::rules::traits::event_args::EventArgs;

    use super::DeclareBlockers;

    #[test]
    fn test_usage() {
        assert_eq!(
            DeclareBlockers::ID,
            rules::EventId("509.1a/declare-blockers")
        );
        assert_eq!(
            DeclareBlockers::HOLDER,
            rules::ArgRef::Arg(DeclareBlockers::BLOCKERS)
        );
        assert_eq!(
            DeclareBlockers::restrictions(),
            Vec::<rules::Restriction>::new(),
        );
        assert_eq!(DeclareBlockers::args(), &[DeclareBlockers::BLOCKERS]);
        let blockers = vec![Entity::PLACEHOLDER];
        let event = DeclareBlockers {
            blockers: blockers.clone(),
        };
        assert_eq!(
            event.arg(DeclareBlockers::BLOCKERS),
            Some(rules::ArgValue::Entities(blockers))
        );
        assert_eq!(
            events::DeclareAttackers::restrictions().len(),
            0,
            "both declaration events have no built-in restrictions",
        );
    }
}
