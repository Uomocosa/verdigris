use crate::prelude::*;
pub const HIGH_GROUND: testing::ReferenceCard = testing::ReferenceCard {
    name: "High Ground",
    definition: || {
        card! {
            logic::CardDefinition::from_enchantment("High Ground", cost![W]);
            all(creature() & controlled_by(YOU)).can_block_an_additional_creature(),
        }
    },
};
// no test_usage necessary
