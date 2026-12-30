use bevy::prelude::Entity;

use crate::terms;

/// One card a rule is acting on: its entity, its name or names (201.2a), and the player
/// who controls it.
#[derive(Debug, Clone)]
pub struct Card {
    pub entity: Entity,
    name: terms::Name,
    controller: terms::PlayerId,
}

impl Card {
    #[must_use]
    pub const fn new(entity: Entity, name: terms::Name, controller: terms::PlayerId) -> Self {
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
    #[must_use] pub fn name(&self) -> terms::Name { self.name.clone() }

    #[must_use] pub const fn controller(&self) -> terms::PlayerId { self.controller }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::terms::{CardName, Name, PlayerId};

    use super::Card;

    #[test]
    fn test_usage() {
        let controller = PlayerId(Entity::from_bits(7));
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
