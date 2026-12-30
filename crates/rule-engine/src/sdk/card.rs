use bevy::prelude::Entity;

use crate::players;
use crate::sdk;

#[derive(Debug, Clone)]
pub struct Card {
    pub(crate) entity: Entity,
    name: sdk::Name,
    controller: players::PlayerId,
}

impl Card {
    pub(crate) const fn new(
        entity: Entity,
        name: sdk::Name,
        controller: players::PlayerId,
    ) -> Self {
        Self {
            entity,
            name,
            controller,
        }
    }
}

#[rustfmt::skip]
impl PartialEq for Card {
    fn eq(&self, other: &Self) -> bool { self.entity == other.entity }
}

#[rustfmt::skip]
impl Card {
    #[must_use] pub fn name(&self) -> sdk::Name { self.name.clone() }

    #[must_use] pub const fn controller(&self) -> players::PlayerId { self.controller }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use vocabulary::terms::CardName;

    use crate::players;
    use crate::sdk::{Card, Name};

    #[test]
    fn test_usage() {
        let controller = players::PlayerId(Entity::from_bits(7));
        let bears = Name {
            names: vec![CardName::from("Grizzly Bears")],
        };
        let card = Card::new(Entity::from_bits(1), bears.clone(), controller);
        assert_eq!(card.controller(), controller);
        assert_eq!(card.name(), bears);
        let renamed = Card::new(Entity::from_bits(1), Name::default(), controller);
        assert_eq!(card, renamed, "a card is the same card at the same entity");
    }
}
