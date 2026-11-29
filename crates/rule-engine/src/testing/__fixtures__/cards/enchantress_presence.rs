use crate::testing::prelude::*;

pub const ENCHANTRESS_PRESENCE: Card = Card {
    name: TestCardName("Enchantress's Presence"),
    definition: || {
        card! {
            cards::CardDefinition::from_enchantment("Enchantress's Presence", cost![2, G]);
            whenever((enchantment_spell() & controlled_by(YOU)).cast(), draw(1)),
        }
    },
};
