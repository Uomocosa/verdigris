use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 702.26c phasing-in status change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct PhaseIn {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for PhaseIn {
    const ID: terms::EventId = terms::EventId("702.26c/phase-in");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::PhaseIn;

    #[test]
    fn phase_in_args_are_bound() {
        let permanent = Entity::PLACEHOLDER;
        let event = PhaseIn {
            permanent,
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(PhaseIn::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(PhaseIn::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(PhaseIn::ID, terms::EventId("702.26c/phase-in"));
        assert_eq!(PhaseIn::HOLDER, terms::ArgRef::Arg(PhaseIn::PERMANENT));
        assert_eq!(PhaseIn::args(), &[PhaseIn::PERMANENT, PhaseIn::CAUSE,]);
    }
}
