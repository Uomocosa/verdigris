use crate::prelude::*;
pub const ENCHANTRESS_PRESENCE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Enchantress's Presence",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Enchantress's Presence", cost![2, G]);
            whenever((enchantment_spell() & controlled_by(YOU)).cast(), draw(1)),
        }
    },
};
