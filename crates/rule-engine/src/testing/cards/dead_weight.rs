use crate::testing::prelude::*;

pub const DEAD_WEIGHT: Card = Card {
    name: TestCardName("Dead Weight"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Dead Weight", cost![B]).subtype(cards::AURA);
            enchant(creature()),
            enchanted().get(pt!(-2, -2)),
        }
    },
};
