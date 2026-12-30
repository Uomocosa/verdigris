use crate::events;
use crate::sdk;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MillInstruction {
    pub player: sdk::PlayerId,
    pub amount: u32,
}

impl sdk::traits::plain_event::PlainEvent for MillInstruction {
    type Engine = events::Mill;

    fn plain(engine: &Self::Engine) -> Self {
        Self {
            player: sdk::PlayerId(engine.player.to_bits()),
            amount: engine.amount,
        }
    }

    fn data(engine: &Self::Engine) -> sdk::EventData {
        let plain = Self::plain(engine);
        sdk::EventData::Mill(plain)
    }

    fn from_data(data: &sdk::EventData) -> Option<&Self> {
        match data {
            sdk::EventData::Mill(mill) => Some(mill),
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::events;
    use crate::players;
    use crate::rules;
    use crate::sdk::traits::plain_event::PlainEvent;
    use crate::sdk::{self, MillInstruction, PlayerId};

    #[test]
    fn test_usage() {
        let engine = events::Mill {
            player: players::PlayerId(Entity::from_bits(7)),
            amount: 3,
            cause: rules::EventId("test"),
        };
        let mill = MillInstruction::plain(&engine);
        assert_eq!(mill.player, PlayerId(7));
        assert_eq!(mill.amount, 3);
        assert_eq!(MillInstruction::data(&engine), sdk::EventData::Mill(mill));
    }
}
