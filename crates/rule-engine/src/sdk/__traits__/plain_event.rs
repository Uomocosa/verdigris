use vocabulary::logic::event::Event;

use crate::sdk;

pub trait PlainEvent: Sized {
    type Engine: Event;

    fn from_data(data: &sdk::EventData) -> Option<Self>;
}

#[cfg(test)]
mod tests {
    use crate::sdk::traits::plain_event::PlainEvent;
    use crate::sdk::{ArgValue, EventData, MillInstruction, NamedArg, PlayerId};

    #[test]
    fn test_usage() {
        let data = EventData {
            id: String::from("701.17a/mill"),
            args: vec![
                NamedArg {
                    name: String::from("player"),
                    value: ArgValue::Player(PlayerId(3)),
                },
                NamedArg {
                    name: String::from("amount"),
                    value: ArgValue::Amount(2),
                },
            ],
        };
        assert_eq!(
            MillInstruction::from_data(&data),
            Some(MillInstruction {
                player: PlayerId(3),
                amount: 2
            })
        );
    }
}
