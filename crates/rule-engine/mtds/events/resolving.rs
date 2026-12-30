use crate::sdk;

pub fn resolving<E: sdk::traits::plain_event::PlainEvent>(events: &sdk::Events) -> Vec<&E> {
    events
        .iter()
        .filter(|entry| entry.phase == sdk::Phase::Resolving)
        .filter_map(|entry| E::from_data(&entry.data))
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::sdk::{EventData, EventEntry, Events, MillInstruction, Phase, PlayerId};

    use super::resolving;

    #[test]
    fn test_usage() {
        let mill = MillInstruction {
            player: PlayerId(1),
            amount: 1,
        };
        let events = Events {
            entries: vec![
                EventEntry {
                    phase: Phase::Resolving,
                    data: EventData::Mill(mill),
                },
                EventEntry {
                    phase: Phase::Done,
                    data: EventData::Mill(mill),
                },
            ],
        };
        assert_eq!(resolving::<MillInstruction>(&events), vec![&mill]);
    }
}
