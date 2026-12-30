use atomic_delegate_macros::atomic_delegates;
use derive_more::{Deref, DerefMut};

use crate::sdk;

#[derive(Debug, Clone, PartialEq, Eq, Default, Deref, DerefMut)]
pub struct Events {
    pub entries: Vec<sdk::EventEntry>,
}

#[atomic_delegates]
impl Events {
    #[must_use]
    pub fn attempt<E: sdk::traits::plain_event::PlainEvent>(&self) -> Vec<E> {}

    #[must_use]
    pub fn resolve<E: sdk::traits::plain_event::PlainEvent>(&self) -> Vec<E> {}

    #[must_use]
    pub fn did<E: sdk::traits::plain_event::PlainEvent>(&self) -> Vec<E> {}
}

#[cfg(test)]
mod tests {
    use crate::sdk::{
        ArgValue, EventData, EventEntry, Events, MillInstruction, NamedArg, Phase, PlayerId,
    };

    #[test]
    fn test_usage() {
        let mill_data = || EventData {
            id: String::from("701.17a/mill"),
            args: vec![
                NamedArg {
                    name: String::from("player"),
                    value: ArgValue::Player(PlayerId(1)),
                },
                NamedArg {
                    name: String::from("amount"),
                    value: ArgValue::Amount(3),
                },
            ],
        };
        let resolving = MillInstruction {
            player: PlayerId(1),
            amount: 3,
        };
        let events = Events {
            entries: vec![
                EventEntry {
                    phase: Phase::Resolve,
                    data: mill_data(),
                },
                EventEntry {
                    phase: Phase::Did,
                    data: mill_data(),
                },
                EventEntry {
                    phase: Phase::Attempt,
                    data: mill_data(),
                },
            ],
        };
        assert_eq!(events.resolve::<MillInstruction>(), vec![resolving]);
        assert_eq!(events.did::<MillInstruction>(), vec![resolving]);
        assert_eq!(events.attempt::<MillInstruction>(), vec![resolving]);
        assert_eq!(
            Events::default().resolve::<MillInstruction>(),
            Vec::<MillInstruction>::new()
        );
    }
}
