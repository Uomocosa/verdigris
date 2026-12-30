use crate::prelude::*;
pub const UPWELLING: testing::ReferenceCard = testing::ReferenceCard {
    name: "Upwelling",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("Upwelling", cost![3, G]);
            all(PLAYER).dont_lose_unspent_mana(),
        }
    },
};
// no test_usage necessary
