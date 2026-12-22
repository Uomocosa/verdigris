use crate::logic::event::Event;
use crate::terms;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// The CR 122.6 game action of putting counters on an object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct PutCounters {
    #[arg]
    pub recipient: Entity,
    #[arg]
    pub kind: terms::CounterId,
    #[arg]
    pub amount: u32,
}

impl Event for PutCounters {
    const ID: terms::EventId = terms::EventId("122.6/put-counters");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::RECIPIENT);
}

#[cfg(test)]
mod tests {
    use crate::POISON;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::PutCounters;

    #[test]
    fn put_counters_args_are_bound() {
        let recipient = Entity::PLACEHOLDER;
        let event = PutCounters {
            recipient,
            kind: POISON,
            amount: 3,
        };
        assert_eq!(
            event.arg(PutCounters::RECIPIENT),
            Some(logic::ArgValue::Entity(recipient))
        );
        assert_eq!(
            event.arg(PutCounters::AMOUNT),
            Some(logic::ArgValue::Amount(3))
        );
        assert_eq!(PutCounters::ID, terms::EventId("122.6/put-counters"));
        assert_eq!(
            PutCounters::HOLDER,
            terms::ArgRef::Arg(PutCounters::RECIPIENT)
        );
        assert_eq!(
            event.arg(PutCounters::KIND),
            Some(logic::ArgValue::Counter(POISON))
        );
        assert_eq!(
            PutCounters::args(),
            &[
                PutCounters::RECIPIENT,
                PutCounters::KIND,
                PutCounters::AMOUNT,
            ]
        );
    }
}
