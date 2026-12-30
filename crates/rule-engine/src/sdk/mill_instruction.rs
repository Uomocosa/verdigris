use vocabulary::logic::event::Event;

use crate::events;
use crate::sdk;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MillInstruction {
    pub player: sdk::PlayerId,
    pub amount: u32,
}

impl sdk::traits::plain_event::PlainEvent for MillInstruction {
    type Engine = events::Mill;

    fn from_data(data: &sdk::EventData) -> Option<Self> {
        if data.id != *Self::Engine::ID {
            return None;
        }
        let player = match data.arg("player") {
            Some(sdk::ArgValue::Player(player)) => *player,
            _ => return None,
        };
        let amount = match data.arg("amount") {
            Some(sdk::ArgValue::Amount(amount)) => *amount,
            _ => return None,
        };
        Some(Self { player, amount })
    }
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
                    value: ArgValue::Player(PlayerId(7)),
                },
                NamedArg {
                    name: String::from("amount"),
                    value: ArgValue::Amount(3),
                },
            ],
        };
        assert_eq!(
            MillInstruction::from_data(&data),
            Some(MillInstruction {
                player: PlayerId(7),
                amount: 3
            })
        );
        let other = EventData {
            id: String::from("999.1/other"),
            args: data.args,
        };
        assert_eq!(MillInstruction::from_data(&other), None);
    }
}
