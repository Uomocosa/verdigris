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
    pub fn resolving<E: sdk::traits::plain_event::PlainEvent>(&self) -> Vec<&E> {}

    #[must_use]
    pub fn done<E: sdk::traits::plain_event::PlainEvent>(&self) -> Vec<&E> {}
}

#[cfg(test)]
mod tests {
    use crate::sdk::{EventData, EventEntry, Events, MillInstruction, Phase, PlayerId};

    #[test]
    fn test_usage() {
        let mill = MillInstruction {
            player: PlayerId(1),
            amount: 3,
        };
        let events = Events {
            entries: vec![
                EventEntry {
                    phase: Phase::Resolving,
                    data: EventData::Mill(mill),
                },
                EventEntry {
                    phase: Phase::Done,
                    data: EventData::Mill(MillInstruction {
                        player: PlayerId(2),
                        amount: 1,
                    }),
                },
            ],
        };
        assert_eq!(events.resolving::<MillInstruction>(), vec![&mill]);
        assert_eq!(events.done::<MillInstruction>().len(), 1);
        assert_eq!(
            Events::default().resolving::<MillInstruction>(),
            Vec::<&MillInstruction>::new()
        );
    }
}
