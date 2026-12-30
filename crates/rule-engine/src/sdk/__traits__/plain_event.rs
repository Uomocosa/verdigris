use vocabulary::logic::event::Event;

use crate::sdk;

pub trait PlainEvent: Sized {
    type Engine: Event;

    fn plain(engine: &Self::Engine) -> Self;

    fn data(engine: &Self::Engine) -> sdk::EventData;

    fn from_data(data: &sdk::EventData) -> Option<&Self>;
}

#[cfg(test)]
mod tests {
    use crate::sdk::{self, EventData, MillInstruction, PlayerId};

    #[test]
    fn test_usage() {
        let mill = MillInstruction {
            player: PlayerId(3),
            amount: 2,
        };
        assert_eq!(
            sdk::traits::plain_event::PlainEvent::from_data(&EventData::Mill(mill)),
            Some(&mill)
        );
    }
}
