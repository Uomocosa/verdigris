use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 122.3 game action of removing counters from an object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct RemoveCounters {
    #[arg]
    pub recipient: Entity,
    #[arg]
    pub kind: terms::CounterId,
    #[arg]
    pub amount: u32,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for RemoveCounters {
    const ID: terms::EventId = terms::EventId("122.3/remove-counters");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::RECIPIENT);
}

#[cfg(test)]
mod tests {
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::RemoveCounters;

    #[test]
    fn remove_counters_args_are_bound() {
        let recipient = Entity::PLACEHOLDER;
        let cause = terms::EventId("704.5q/counter-cancellation");
        let event = RemoveCounters {
            recipient,
            kind: PLUS_ONE_PLUS_ONE,
            amount: 1,
            cause,
        };
        assert_eq!(
            event.arg(RemoveCounters::RECIPIENT),
            Some(logic::ArgValue::Entity(recipient))
        );
        assert_eq!(
            event.arg(RemoveCounters::KIND),
            Some(logic::ArgValue::Counter(PLUS_ONE_PLUS_ONE))
        );
        assert_eq!(
            event.arg(RemoveCounters::AMOUNT),
            Some(logic::ArgValue::Amount(1))
        );
        assert_eq!(
            event.arg(RemoveCounters::CAUSE),
            Some(logic::ArgValue::Event(cause))
        );
        assert_eq!(RemoveCounters::ID, terms::EventId("122.3/remove-counters"));
        assert_eq!(
            RemoveCounters::HOLDER,
            terms::ArgRef::Arg(RemoveCounters::RECIPIENT)
        );
        assert_eq!(
            RemoveCounters::args(),
            &[
                RemoveCounters::RECIPIENT,
                RemoveCounters::KIND,
                RemoveCounters::AMOUNT,
                RemoveCounters::CAUSE,
            ]
        );
    }
}
