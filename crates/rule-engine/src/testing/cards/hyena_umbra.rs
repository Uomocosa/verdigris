use crate::testing::prelude::*;

pub const HYENA_UMBRA: Card = Card {
    name: TestCardName("Hyena Umbra"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Hyena Umbra", cost![W])
                .subtype(cards::AURA);
            enchant(creature()),
            enchanted().get(pt!(1, 1)),
            enchanted().gain(first_strike()),
            umbra_armor(),
        }
    },
};
