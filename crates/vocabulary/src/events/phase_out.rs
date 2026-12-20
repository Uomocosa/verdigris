use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 702.26b phasing-out status change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct PhaseOut {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for PhaseOut {
    const ID: terms::EventId = terms::EventId("702.26b/phase-out");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::PhaseOut;

    #[test]
    fn phase_out_args_are_bound() {
        let permanent = Entity::PLACEHOLDER;
        let event = PhaseOut {
            permanent,
            cause: terms::EventId("608.2/resolve"),
        };
        assert_eq!(
            event.arg(PhaseOut::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(PhaseOut::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("608.2/resolve")))
        );
        assert_eq!(PhaseOut::ID, terms::EventId("702.26b/phase-out"));
        assert_eq!(PhaseOut::HOLDER, terms::ArgRef::Arg(PhaseOut::PERMANENT));
        assert_eq!(PhaseOut::args(), &[PhaseOut::PERMANENT, PhaseOut::CAUSE,]);
    }
}
