use crate::sdk;

pub fn resolve<E: sdk::traits::plain_event::PlainEvent>(events: &sdk::Events) -> Vec<E> {
    events
        .iter()
        .filter(|entry| entry.phase == sdk::Phase::Resolve)
        .filter_map(|entry| E::from_data(&entry.data))
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::sdk::{
        ArgValue, EventData, EventEntry, Events, MillInstruction, NamedArg, Phase, PlayerId,
    };

    use super::resolve;

    #[test]
    fn test_usage() {
        let data = || EventData {
            id: String::from("701.17a/mill"),
            args: vec![
                NamedArg {
                    name: String::from("player"),
                    value: ArgValue::Player(PlayerId(1)),
                },
                NamedArg {
                    name: String::from("amount"),
                    value: ArgValue::Amount(1),
                },
            ],
        };
        let events = Events {
            entries: vec![
                EventEntry {
                    phase: Phase::Resolve,
                    data: data(),
                },
                EventEntry {
                    phase: Phase::Did,
                    data: data(),
                },
            ],
        };
        assert_eq!(
            resolve::<MillInstruction>(&events),
            vec![MillInstruction {
                player: PlayerId(1),
                amount: 1
            }]
        );
    }
}
