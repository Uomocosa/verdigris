use bevy::prelude::Entity;

use crate::cards;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestAbility {
    Activated {
        source: Entity,
    },
    Only {
        source: Entity,
    },
    Mana {
        source: Entity,
        produces: cards::ManaType,
    },
}
