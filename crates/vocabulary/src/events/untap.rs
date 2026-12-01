use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Untap {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Untap {
    const ID: terms::EventId = terms::EventId("701.26b/untap");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}

#[cfg(test)]
mod tests {
    use super::Untap;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;
    use bevy::prelude::Entity;

    #[test]
    fn test_usage() {
        let permanent = Entity::PLACEHOLDER;
        let event = Untap {
            permanent,
            cause: terms::EventId("502.3/untap-step"),
        };
        assert_eq!(
            event.arg(Untap::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(Untap::CAUSE),
            Some(logic::ArgValue::Event(terms::EventId("502.3/untap-step")))
        );
        assert_eq!(Untap::ID, terms::EventId("701.26b/untap"));
        assert_eq!(Untap::HOLDER, terms::ArgRef::Arg(Untap::PERMANENT));
        assert_eq!(Untap::restrictions(), Vec::new());
        assert_eq!(Untap::args(), &[Untap::PERMANENT, Untap::CAUSE,]);
    }
}
