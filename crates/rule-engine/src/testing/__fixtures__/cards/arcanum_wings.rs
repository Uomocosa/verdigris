use crate::testing::prelude::*;

pub const ARCANUM_WINGS: Card = Card {
    name: TestCardName("Arcanum Wings"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Arcanum Wings", cost![1, U])
                .subtype(cards::AURA);
            enchant(creature()),
            enchanted().gain(flying()),
            aura_swap(cost![2, U]),
        }
    },
};
