use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

#[derive(Debug, Clone, PartialEq, Eq, Hash, EventArgs)]
pub struct DeclareBlockers {
    #[arg]
    pub blockers: Vec<Entity>,
}

impl Event for DeclareBlockers {
    const ID: terms::EventId = terms::EventId("509.1a/declare-blockers");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::BLOCKERS);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use crate::events;

    use super::DeclareBlockers;

    #[test]
    fn test_usage() {
        assert_eq!(
            DeclareBlockers::ID,
            terms::EventId("509.1a/declare-blockers")
        );
        assert_eq!(
            DeclareBlockers::HOLDER,
            terms::ArgRef::Arg(DeclareBlockers::BLOCKERS)
        );
        assert_eq!(
            DeclareBlockers::restrictions(),
            Vec::<terms::Restriction>::new(),
        );
        assert_eq!(DeclareBlockers::args(), &[DeclareBlockers::BLOCKERS]);
        let blockers = vec![Entity::PLACEHOLDER];
        let event = DeclareBlockers {
            blockers: blockers.clone(),
        };
        assert_eq!(
            event.arg(DeclareBlockers::BLOCKERS),
            Some(logic::ArgValue::Entities(blockers))
        );
        assert_eq!(
            events::DeclareAttackers::restrictions().len(),
            0,
            "both declaration events have no built-in restrictions",
        );
    }
}
