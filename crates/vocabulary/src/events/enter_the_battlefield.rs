use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct EnterTheBattlefield {
    #[arg]
    pub permanent: Entity,
}

impl Event for EnterTheBattlefield {
    const ID: terms::EventId = terms::EventId("110.1/enter-the-battlefield");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::EnterTheBattlefield;

    #[test]
    fn test_usage() {
        let permanent = Entity::PLACEHOLDER;
        let event = EnterTheBattlefield { permanent };
        assert_eq!(
            event.arg(EnterTheBattlefield::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            EnterTheBattlefield::ID,
            terms::EventId("110.1/enter-the-battlefield")
        );
        assert_eq!(
            EnterTheBattlefield::HOLDER,
            terms::ArgRef::Arg(EnterTheBattlefield::PERMANENT)
        );
        assert_eq!(EnterTheBattlefield::restrictions(), Vec::new());
        assert_eq!(
            EnterTheBattlefield::args(),
            &[EnterTheBattlefield::PERMANENT,]
        );
    }
}
