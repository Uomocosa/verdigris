use derive_more::Deref;

use crate::traits::heard::Heard;
use magic_vocabulary::logic::EventById;

#[derive(Debug, Clone, PartialEq, Eq, Default, Deref)]
pub struct Events {
    pub events: Vec<EventById>,
}

#[rustfmt::skip]
impl Events {
    #[must_use] pub fn resolve<E: Heard>(&self) -> Vec<E> { self.iter().filter_map(E::heard).collect() }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::events::Events;
    use magic_vocabulary::events::{LoseLife, Mill};
    use magic_vocabulary::logic::EventById;
    use magic_vocabulary::terms;

    #[test]
    fn test_usage() {
        let player = terms::PlayerId(Entity::from_bits(1));
        let events = Events {
            events: vec![
                EventById::lose_life(player, 3),
                EventById::lose_life(player, 2),
            ],
        };
        let losses = events.resolve::<LoseLife>();
        assert_eq!(losses.len(), 2);
        assert_eq!(losses.first().map(|loss| loss.amount), Some(3));
        assert_eq!(events.resolve::<Mill>().len(), 0);
    }
}
