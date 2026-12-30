use crate::prelude::*;
pub const ENCHANTRESS_PRESENCE: testing::ReferenceCard = testing::ReferenceCard {
    name: "Enchantress's Presence",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Enchantress's Presence", cost![2, G]);
            whenever(YOU.cast(spell() & ENCHANTMENT), |_| draw(1)),
        }
    },
};
// no test_usage necessary
