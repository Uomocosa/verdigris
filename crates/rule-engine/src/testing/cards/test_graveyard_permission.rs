use crate::events;
use crate::testing::prelude::*;

pub const TEST_GRAVEYARD_PERMISSION: Card = Card {
    name: TestCardName("Test Graveyard Permission"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Test Graveyard Permission", cost![2, U]);
            all(card() & owned_by(YOU)).allow(
                events::cast::NOT_IN_HAND,
                events::Cast::SPELL.is_in(GRAVEYARD.of(events::Cast::CASTER)),
                events::Cast::SPELL,
            ),
        }
    },
};
